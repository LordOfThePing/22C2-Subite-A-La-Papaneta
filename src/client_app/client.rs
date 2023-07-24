//! Models the connection of a server to a client.

use super::client_view_controller::ClientViewController;
use super::observer::Observer;
use crate::client_app::channel::Channel;
use crate::client_app::ctcp_connection::CtcpConnection;
use crate::client_app::ctcp_view_controller::CtcpViewController;
use crate::command_result as cr;
use std::{
    default::Default, 
    fs::{File, OpenOptions}, 
    io::{BufRead, BufReader}, 
    io::{Error, ErrorKind}, 
    io::{Read, Seek, SeekFrom, Write}, 
    net::{Shutdown, TcpListener, TcpStream}, 
    path::Path, 
    process::Command, 
    sync::mpsc::Receiver, 
    sync::{Arc, Mutex}, 
    thread::JoinHandle, 
    time::Duration, 
    {env, thread}, 
};


use crypto_box::{SalsaBox, PublicKey, SecretKey, aead::{Aead, AeadCore}};
use serde::{Deserialize, Serialize};

use serde_encrypt::{
    serialize::impls::BincodeSerializer,
    shared_key::SharedKey,
    traits::SerdeEncryptSharedKey,
};

use sha::{sha1::Sha1, utils::{Digest, DigestExt}};

static DCC_PACKET_SIZE_IN_BYTES: usize = 8192;
static HASH_SIZE_IN_BYTES: usize = 20; 
static ENCRYPT_SIZE_IN_BYTES: usize = 16;
static NONCE_SIZE: usize = 24;
static CONTENT_MAX_SIZE_IN_BYTES: usize = 
    DCC_PACKET_SIZE_IN_BYTES -
    HASH_SIZE_IN_BYTES -
    ENCRYPT_SIZE_IN_BYTES - 
    NONCE_SIZE; 

pub enum DCCAnswerType {
    ACCEPTED(Option<usize>),
    REJECTED,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Buffer {
    content: Vec<u8>
}

impl SerdeEncryptSharedKey for Buffer {
    type S = BincodeSerializer<Self>;  // you can specify serializer implementation (or implement it by yourself).
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SharedKeyBuffer {
    content: SharedKey
}

impl SerdeEncryptSharedKey for SharedKeyBuffer {
    type S = BincodeSerializer<Self>;  // you can specify serializer implementation (or implement it by yourself).
}


///Its main methods are connection and listen
pub struct Client {
    pub sv_hostname: Option<String>,
    pub socket: Option<TcpStream>,
    pub channels: Vec<Channel>,
    pub channels_trying_to_join: Vec<String>,
    pub ctcp_connections: Vec<CtcpConnection>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Client {
        Client {
            sv_hostname: None,
            socket: None,
            channels: vec![],
            channels_trying_to_join: vec![],
            ctcp_connections: vec![],
        }
    }
    /// Connects the client to a socket in the ip received
    pub fn connect(&mut self, server_ip: String) -> Result<(), Error> {
        let socket = TcpStream::connect(&server_ip)?;
        self.socket = Some(socket);
        self.sv_hostname = Some(server_ip);
        Ok(())
    }
    pub fn set_password(&mut self, pass: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                let command = format!("PASS {}\n", pass);
                s.write_all(command.as_bytes())?;
                let mut reader = BufReader::new(s);
                let mut buf = String::new();
                reader.read_line(&mut buf).unwrap();

                if buf == cr::ok().to_string() {
                    Ok(())
                } else {
                    Err(Error::new(ErrorKind::Other, buf))
                }
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }
    pub fn login(&mut self, nick: String, pass: String, realn: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                let command = format!("LOGIN {} {} :{}\n", nick, pass, realn);
                s.write_all(command.as_bytes())?;
                let mut reader = BufReader::new(s);
                let mut buf = String::new();
                reader.read_line(&mut buf).unwrap();

                if buf == cr::ok().to_string() {
                    Ok(())
                } else {
                    Err(Error::new(ErrorKind::Other, buf))
                }
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }
    pub fn set_nickname(&mut self, nick: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                let command = format!("NICK {}\n", nick);
                s.write_all(command.as_bytes())?;
                let mut reader = BufReader::new(s);
                let mut buf = String::new();
                reader.read_line(&mut buf).unwrap();

                if buf == cr::ok().to_string() {
                    Ok(())
                } else {
                    Err(Error::new(ErrorKind::Other, buf))
                }
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }

    pub fn set_username(&mut self, realn: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                let user = get_user_values()?;
                let command = format!(
                    "USER {} {} {} :{}\n",
                    user[0].replace(['\n', ' '], ""),
                    "NA", //user[1].replace('\n', "").replace(' ', ""),
                    "NA", //user[2].replace('\n', "").replace(' ', ""),
                    realn.replace('\n', "")
                );
                s.write_all(command.as_bytes())?;
                let mut reader = BufReader::new(s);
                let mut buf = String::new();
                reader.read_line(&mut buf).unwrap();

                if buf == cr::ok().to_string() {
                    Ok(())
                } else {
                    Err(Error::new(ErrorKind::Other, buf))
                }
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }
    pub fn add_trying_to_join_channel(&mut self, channel: String) {
        self.channels_trying_to_join.push(channel);
    }
    pub fn remove_trying_to_join_channel(&mut self, channel: String) {
        let index = self
            .channels_trying_to_join
            .iter()
            .position(|ch| *ch == channel)
            .unwrap();
        self.channels_trying_to_join.remove(index);
    }
    pub fn is_trying_to_join_channel(&self, channel: String) -> bool {
        self.channels_trying_to_join.iter().any(|ch| *ch == channel)
    }

    pub fn join_channel(&mut self, channel: String) {
        self.channels.push(Channel::new(channel));
    }
    pub fn is_in_channel(&self, channel: String) -> bool {
        self.channels.iter().any(|e| e.name == channel)
    }
    pub fn index_of_channel(&self, channel: String) -> Option<i32> {
        for (idx, c) in self.channels.iter().enumerate() {
            if c.name == channel {
                return Some(idx as i32);
            }
        }
        None
    }
    pub fn add_log_to_channel(&mut self, channel: String, message: String) {
        match self.channels.iter_mut().find(|c| c.name == channel) {
            None => {}
            Some(c) => c.add_to_log(message),
        }
    }
    pub fn part_channel(&mut self, index: usize) {
        self.channels.remove(index);
    }
    pub fn get_log_from_channel(&self, channel: String) -> Option<&Vec<String>> {
        match self.channels.iter().find(|c| c.name == channel) {
            None => None,
            Some(c) => Some(c.get_log()),
        }
    }
    /// Listens for messages in the connection to the server. When a message is received from the server,
    /// it is sent to the client view controller to be handled.
    pub fn listen(
        &self,
        wrapped_observer: Arc<Mutex<ClientViewController>>,
    ) -> Result<JoinHandle<()>, Error> {
        match &self.socket {
            Some(s) => {
                let listen_socket = s.try_clone()?;
                let handle = thread::spawn(move || {
                    let reader = BufReader::new(listen_socket);
                    let lines = reader.lines();
                    // iteramos las lineas que recibimos de nuestro cliente
                    for line in lines {
                        match line {
                            Ok(line) => {
                                println!("Recibido del server: {:?}", line);
                                let mut observer = wrapped_observer.lock().unwrap();
                                observer.on_notify(line.clone(), "".to_string());
                            }
                            Err(e) => {
                                println!("Se corto la conexion: {:?}", e);
                                let mut observer = wrapped_observer.lock().unwrap();
                                observer
                                    .on_notify("ERROR EN LA CONEXION".to_string(), "".to_string());
                                break;
                            }
                        }
                    }
                });
                Ok(handle)
            }

            None => Err(Error::new(ErrorKind::Other, "No hay socket para escuchar")),
        }
    }
    //Sender
    pub fn start_ctcp_chat(
        &self,
        user: String,
        port: String,
        wrapped_observer: Arc<Mutex<CtcpViewController>>,
        connection_answer: Receiver<bool>,
    ) {
        let _handle = thread::spawn(move || {
            let addr = format!("0.0.0.0:{}", port);
            println!("Escuchando en {addr}");
            let listener = TcpListener::bind(addr).unwrap();
            if let Ok(has_accepted) = connection_answer.recv_timeout(Duration::from_secs(60)) {
                if has_accepted {
                    //Tener una pipe para comunicarse con main context
                    if let Ok((new_stream, _address)) = listener.accept() {
                        println!("Socket Abierto");
                        let mut observer = wrapped_observer.lock().unwrap();
                        observer.start_ctcp_conn(user.clone());
                        //Clonamos el stream 1 vez, para tener un stream escuchando y uno escribiendo.
                        let stream_clone = new_stream.try_clone().unwrap();
                        observer.new_user_ctcp(user.clone(), stream_clone);
                        let reader = BufReader::new(new_stream);
                        let lines = reader.lines();
                        // iteramos las lineas que recibimos de nuestro cliente
                        for line in lines {
                            match line {
                                Ok(line) => {
                                    println!(
                                        "Recibido del usuario x ctcp{}: {:?}",
                                        user.clone(),
                                        line
                                    );
                                    let l: u8 = 1;
                                    let c = l as char;
                                    let message = format!("{} DCC CLOSE {}", c, c);
                                    if line == message {
                                        //Si el cliente ctcp al q tamos conectamos nos pone DCC CLOSE
                                        //Tenemos q avisarle a la interfaz y salir del loop de lectura.
                                        observer.close_message(user.clone());
                                        break;
                                    }
                                    observer.on_notify(line.clone(), user.clone());
                                }
                                Err(e) => {
                                    println!("Se corto la conexion: {:?}", e);
                                    observer.on_notify(
                                        "ERROR EN LA CONEXION".to_string(),
                                        user.clone(),
                                    );
                                    break;
                                }
                            }
                        }
                    } else {
                        println!("No se pudo abrir el socket");
                    }
                }
            }
        });
    }
    pub fn connect_to_ctcp_chat(
        &mut self,
        user: String,
        address: String,
        wrapped_observer: Arc<Mutex<CtcpViewController>>,
    ) {
        println!("Conectandose a {address}");
        let res = TcpStream::connect(&address);
        match res {
            Ok(socket) => {
                let new_ctcp = CtcpConnection::new(
                    user.clone(),
                    Arc::new(Mutex::new(socket.try_clone().unwrap())),
                );
                let msg = format!("PRIVMSG {user} :{}ACCEPT CTC CHAT{}", 1 as char, 1 as char);
                if let Err(e) = self.write(msg) {println!("Error on Write: {e}");}
                self.ctcp_connections.push(new_ctcp);
                let mut observer = wrapped_observer.lock().unwrap();
                observer.start_ctcp_conn(user.clone());
                drop(observer);
                let socket_aux = socket;
                let _handle = thread::spawn(move || {
                    //Tener una pipe para comunicarse con main context
                    let reader = BufReader::new(socket_aux);
                    let lines = reader.lines();
                    // iteramos las lineas que recibimos de nuestro cliente
                    for line in lines {
                        match line {
                            Ok(line) => {
                                println!("Recibido del usuario x ctcp{}: {:?}", user.clone(), line);
                                let l: u8 = 1;
                                let c = l as char;
                                let message = format!("{} DCC CLOSE {}", c, c);
                                let mut observer = wrapped_observer.lock().unwrap();
                                if line == message {
                                    //Si el cliente ctcp al q tamos conectamos nos pone DCC CLOSE
                                    //Tenemos q avisarle a la interfaz y salir del loop de lectura.
                                    observer.close_message(user.clone());
                                    break;
                                }
                                observer.on_notify(line.clone(), user.clone());
                            }
                            Err(e) => {
                                println!("Se corto la conexion: {:?}", e);
                                let mut observer = wrapped_observer.lock().unwrap();
                                observer.on_notify("ERROR EN LA CONEXION".to_string(), user.clone());
                                break;
                            }
                        }
                    }
                });
            }
            Err(err) => {
                println!("Error al conectarse a la address {:?}", err);
                let msg = format!("PRIVMSG {user} :{}REJECT CTC CHAT{}", 1 as char, 1 as char);
                //Armar popup
                if let Err(e) = self.write(msg) {println!("Error on Write: {e}");}
            }
        }
    }

    pub fn connect_to_ctcp_send(
        &mut self,
        user: String,
        address: String,
        filename: String,
        filesize: String,
        wrapped_observer: Arc<Mutex<CtcpViewController>>,
        resume_offset: Option<usize>,
    ) {
        match TcpStream::connect(&address) {
            Ok(mut socket) => {
                let filesize = filesize.parse::<usize>().unwrap();
                //observer.event_start_ctcp_conn(user.clone());
                //drop(observer);

                let _handle = thread::spawn(move || {
                    let mut file;

                    let total_bytes_to_read;
                    let downloads_path = Path::new("./Downloads");
                    if !downloads_path.exists() && std::fs::create_dir(downloads_path).is_err() {
                        return println!("Couldn't create Downloads folder");
                    }
                    let dir = "./Downloads/".to_string() + &filename;
                    let path = Path::new(&dir);

                    /* "resume_offset" llega como param segun se haga resume o no*/
                    match resume_offset {
                        None => {
                            //no se hace resume
                            if path.exists() {
                                std::fs::remove_file(path.as_os_str()).unwrap();
                            }
                            total_bytes_to_read = filesize;
                            file = OpenOptions::new()
                                .read(true)
                                .write(true)
                                .create(true)
                                .open(path.as_os_str())
                                .unwrap();
                        }
                        Some(offset) => {
                            //se hace resume
                            file = match OpenOptions::new().append(true).open(path.as_os_str()) {
                                Ok(f) => f,
                                Err(_) => return,
                            };

                            if offset < filesize {
                                total_bytes_to_read = filesize - offset;
                            } else {
                                total_bytes_to_read = 0;
                            };
                        }
                    }

                    // INTERCAMBIO DE KEY
                    let mut rng = crypto_box::aead::OsRng;
                    let receiver_key = SecretKey::generate(&mut rng);
                    
                    
                    let mut buf_recv: Vec<u8> = vec![0u8; crypto_box::KEY_SIZE];
                    if socket.read(&mut buf_recv).is_err(){
                        println!("Error recibiendo pubkey");
                        let mut observer = wrapped_observer.lock().unwrap();
                        observer.download_failed(user.clone(), address.clone());
                        return;
                    }
                    
                    let buf_conv: [u8; 32] = buf_recv.try_into().unwrap();
                    let recv_pubkey = PublicKey::from(buf_conv);
                    
                    let combined_key = SalsaBox::new(&recv_pubkey, &receiver_key); 
                    
                    
                    let buf_send: [u8; 32] = receiver_key.public_key().as_bytes().clone();
                    if socket.write_all(&buf_send).is_err() {
                        let mut observer =
                            wrapped_observer.lock().unwrap();
                        observer
                            .download_failed(user.clone(), address.clone());
                        println!("Error en el envio de pubkey");
                        return;
                    }

                    
                    let mut bytes_already_read = 0;
                    let mut contador: u64 = 0;
                    while bytes_already_read < total_bytes_to_read {
                        let bytes_to_read = 
                            if total_bytes_to_read - bytes_already_read  + HASH_SIZE_IN_BYTES + ENCRYPT_SIZE_IN_BYTES + NONCE_SIZE < DCC_PACKET_SIZE_IN_BYTES {
                                total_bytes_to_read - bytes_already_read + HASH_SIZE_IN_BYTES + ENCRYPT_SIZE_IN_BYTES + NONCE_SIZE
                            } else {
                                DCC_PACKET_SIZE_IN_BYTES
                            };
                        let mut buf_ser_enc = vec![0u8; bytes_to_read];
                        let mut hasher = Sha1::default(); 
                        match socket.read(&mut buf_ser_enc) {
                            Ok(n) => {

                                if n != bytes_to_read {
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.download_failed(user.clone(), address.clone());
                                    println!("Error while receiving bytes");
                                    break;
                                }
                                
                                // Control de Integridad
                                let n_bytes = n - HASH_SIZE_IN_BYTES; 
                                let hash_recv = buf_ser_enc.split_off(n_bytes);
                                let hash_cmp = hasher.digest(&buf_ser_enc).to_bytes();
                                println!("Hash recibido: {:?}", hash_recv); 
                                println!("Hash comparado: {:?}", hash_cmp); 
                                if hash_cmp != hash_recv { 
                                    println!("Los hashes difieren"); 
                                    let mut observer =
                                    wrapped_observer.lock().unwrap();
                                    observer.download_failed(user.clone(), address.clone());
                                    break;
                                }
                                let n_bytes = n_bytes - NONCE_SIZE; 
                                let nonce_recv:&[u8] = &buf_ser_enc.split_off(n_bytes); 
                                
                                // Desencriptado
                                let nonce = crypto_box::Nonce::from_slice(&nonce_recv); 
                                let buf = combined_key.decrypt(&nonce, &buf_ser_enc[..]).unwrap();

                                let mut observer = wrapped_observer.lock().unwrap();
                                observer.acknowledge(user.clone(), address.clone(), n_bytes);
                                contador += 1;
                                println!("Packet N°: {:?}", contador);
                                println!("Bytes recibidos {:?}", buf.len());
                                if file.write_all(&buf).is_err() {
                                    println!("Error en la conexión CTCP");
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.download_failed(user.clone(), address.clone());
                                    return;
                                };
                                if socket.write_all(buf.len().to_string().as_bytes()).is_err() {};
                                bytes_already_read += buf.len();
                            }
                            Err(_) => {
                                println!("Error while reading file");
                                let mut observer = wrapped_observer.lock().unwrap();
                                observer.download_failed(user.clone(), address.clone());
                                break;
                            }
                        }
                    }

                    // VERIFICAR INTEGRIDAD

                    let mut observer = wrapped_observer.lock().unwrap();
                    observer.download_finish(user.clone(), address.clone());
                });
            }
            Err(_) => {
                println!("Error de conexión, verifique que los puertos estén abiertos");
                let mut observer = wrapped_observer.lock().unwrap();
                observer.download_failed(user, address);
            }
        }
    }

    pub fn get_stream_from_ctcp(&mut self, user: String) -> Option<Arc<Mutex<TcpStream>>> {
        match self.ctcp_connections.iter_mut().find(|c| c.user == user) {
            None => None,
            Some(c) => Some(c.stream.clone()),
        }
    }
    pub fn index_of_ctcp(&self, user: String) -> Option<i32> {
        for (idx, c) in self.ctcp_connections.iter().enumerate() {
            if c.user == user {
                return Some(idx as i32);
            }
        }
        None
    }
    pub fn remove_ctcp(&mut self, index: usize) {
        self.ctcp_connections.remove(index);
    }
    pub fn write_to_ctcp(&mut self, user: String, message: String) -> Result<(), Error> {
        let socket = self.get_stream_from_ctcp(user).unwrap();
        let mut aux = socket.lock().unwrap();
        aux.write_all(message.as_bytes())?;
        // El reader le quita el salto de linea, así que se lo mando aparte
        aux.write_all("\n".as_bytes())?;
        Ok(())
    }
    pub fn add_new_ctcp_connection(&mut self, user: String, stream: Arc<Mutex<TcpStream>>) {
        let new_ctcp = CtcpConnection::new(user, stream);
        self.ctcp_connections.push(new_ctcp);
    }
    pub fn close_ctcp_connection(&mut self, user: String) {
        let l: u8 = 1;
        let c = l as char;
        let message = format!("{} DCC CLOSE {}", c, c);
        if self.write_to_ctcp(user.clone(), message).is_err() {};
        let socket = self.get_stream_from_ctcp(user).unwrap();
        let aux = socket.lock().unwrap();
        aux.shutdown(Shutdown::Read).unwrap();
        aux.shutdown(Shutdown::Write).unwrap();
    }
    pub fn remove_ctcp_connection(&mut self, user: String) {
        let idx = self.index_of_ctcp(user).unwrap();
        self.remove_ctcp(idx as usize);
    }
    pub fn add_log_to_ctcp(&mut self, user: String, message: String) {
        match self.ctcp_connections.iter_mut().find(|c| c.user == user) {
            None => {}
            Some(c) => c.add_to_log(message),
        }
    }

    pub fn get_log_from_ctcp(&self, user: String) -> Option<&Vec<String>> {
        match self.ctcp_connections.iter().find(|c| c.user == user) {
            None => None,
            Some(c) => Some(c.get_log()),
        }
    }

    pub fn write(&mut self, line: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                // lines nos devuelve un iterador de Result(string), agarramos el string adentro
                println!("Enviando: {:?}", line);
                s.write_all(line.as_bytes())?;
                // El reader le quita el salto de linea, así que se lo mando aparte
                s.write_all("\n".as_bytes())?;
                Ok(())
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }

    pub fn start_ctcp_send(
        &self,
        port: String,
        file_name_and_size: (String, usize),
        wrapped_observer: Arc<Mutex<CtcpViewController>>,
        answer_receiver: Receiver<DCCAnswerType>,
        compress: bool,
        user: String,
    ) {
        let _handle = thread::spawn(move || {
            let addr = format!("0.0.0.0:{}", port);
            println!("Escuchando en {addr}");
            if let Ok(listener) = TcpListener::bind(addr.clone()) {
                if let Ok(answer_received) = answer_receiver.recv_timeout(Duration::from_secs(60)) {
                    match answer_received {
                        DCCAnswerType::ACCEPTED(resume_offset) => {
                            //Tener una pipe para comunicarse con main context
                            if let Ok((mut new_stream, _address)) = listener.accept() {
                                println!("Socket Abierto");

                                let offset;
                                let total_bytes_to_read;

                                match resume_offset {
                                    None => {
                                        offset = 0;
                                        total_bytes_to_read = file_name_and_size.1;
                                    }
                                    Some(n) => {
                                        offset = n;
                                        total_bytes_to_read = file_name_and_size.1 - n;
                                    }
                                }

                                // INTERCAMBIO DE KEYS
                                let mut rng = crypto_box::aead::OsRng;
                                let sender_key = SecretKey::generate(&mut rng);
                                let buf_send: [u8; 32] = sender_key.public_key().as_bytes().clone();


                                println!("BUFLEN: {}", buf_send.len());
                                if new_stream.write_all(&buf_send).is_err() {
                                    let mut observer =
                                        wrapped_observer.lock().unwrap();
                                    observer
                                        .download_failed(user.clone(), addr);
                                    println!("Error en el envío de la pubkey");
                                    return;
                                }

                                let mut buf_recv: Vec<u8> = vec![0u8; crypto_box::KEY_SIZE];
                                if new_stream.read(&mut buf_recv).is_err(){
                                    println!("Error recibiendo pubkey");
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.download_failed(user.clone(), addr.clone());
                                    return;
                                }
                                let buf_conv: [u8; 32] = buf_recv.try_into().unwrap();
                                let recv_pubkey = PublicKey::from(buf_conv);
                                
                                let combined_key = SalsaBox::new(&recv_pubkey, &sender_key); 

                                /////Leer el archivo
                                // let fname: &std::ffi::OsStr;
                                // let aux: String;
                                // let mut zipped_file_path: &Path = Path::new("");

                                let mut observer = wrapped_observer.lock().unwrap();
                                observer.start_progress_info(
                                    user.clone(),
                                    addr.clone(),
                                    file_name_and_size.0.clone(),
                                    file_name_and_size.1.to_string(),
                                    offset.to_string(),
                                );
                                drop(observer);

                                let mut f = match File::open(&file_name_and_size.0) {
                                    Ok(f) => f,
                                    Err(_) => {
                                        let mut observer = wrapped_observer.lock().unwrap();
                                        observer.download_failed(user.clone(), addr);
                                        println!("Error opening file for sending");
                                        return;
                                    }
                                };
                                if f.seek(SeekFrom::Start(offset as u64)).is_ok() {
                                    let mut bytes_already_read = 0;
                                    while bytes_already_read < total_bytes_to_read {
                                        let bytes_to_read = 
                                            if total_bytes_to_read - bytes_already_read < CONTENT_MAX_SIZE_IN_BYTES {
                                                total_bytes_to_read - bytes_already_read
                                            } else {
                                                CONTENT_MAX_SIZE_IN_BYTES
                                            };
                                        
                                        let mut buf = vec![0u8; bytes_to_read];
                                        let mut hasher = Sha1::default(); 
                                        let hash_sent; 
                                        match f.read(&mut buf) {
                                            Ok(_) => {
                                                // Encriptado
                                                let nonce = SalsaBox::generate_nonce(&mut rng);
                                                let mut buf_encrypted = combined_key.encrypt(&nonce, &buf[..]).unwrap();
                                                
                                                // Control de Integridad
                                                buf_encrypted.append(&mut nonce.to_vec());
                                                hash_sent = hasher.digest(&buf_encrypted).to_bytes();
                                                buf_encrypted.append(&mut hash_sent.clone());
                                                
                                                if new_stream.write_all(&buf_encrypted).is_err() {
                                                    let mut observer =
                                                        wrapped_observer.lock().unwrap();
                                                    observer.download_failed(user.clone(), addr);
                                                    println!("Error en la conexión DCC");
                                                    return;
                                                }
                                            }
                                            Err(_) => {
                                                let mut observer = wrapped_observer.lock().unwrap();
                                                observer
                                                    .download_failed(user.clone(), addr.clone());
                                                println!("Error while reading file");
                                                break;
                                            }
                                        }
                                        //if le llegaron todos seguir el loop;  si no ERR, break.
                                        let buflen: usize =
                                            DCC_PACKET_SIZE_IN_BYTES.to_string().len();
                                        let mut buf_ack = vec![0u8; buflen];
                                        match new_stream.read(&mut buf_ack) {
                                            Ok(_) => {
                                                let buf_ack_filtered: Vec<u8> = buf_ack
                                                    .into_iter()
                                                    .filter(|x| (48..58).contains(x))
                                                    .collect();

                                                let mut acumulador = 0;
                                                for i in 0..buf_ack_filtered.len() {
                                                    let digit = (buf_ack_filtered[i] as char)
                                                        .to_digit(10)
                                                        .unwrap()
                                                        as usize;

                                                    acumulador += digit
                                                        * (10_usize.pow(
                                                            (buf_ack_filtered.len() - i - 1) as u32,
                                                        ));
                                                }
                                                //let bytes_read = buf_ack_filtered.read_u32::<BigEndian>().unwrap();
                                                //let bytes_read = u32::from_be_bytes(buf_ack_filtered);
                                                if acumulador != bytes_to_read {
                                                    println!("Se recibieron menos bytes de los que se enviaron");
                                                    println!("Se recibieron menos bytes de los que se enviaron {acumulador}/{bytes_to_read}");
                                                    let mut observer =
                                                        wrapped_observer.lock().unwrap();
                                                    observer.download_failed(
                                                        user.clone(),
                                                        addr.clone(),
                                                    );
                                                    break;
                                                }           
                                                
                                                let mut observer = wrapped_observer.lock().unwrap();
                                                observer.acknowledge(
                                                    user.clone(),
                                                    addr.clone(),
                                                    acumulador,
                                                );

                                                bytes_already_read += acumulador;
                                                println!(
                                                    "Sent: {:.3}MB / {:.3}MB",
                                                    (bytes_already_read as f64) / 1000000.0,
                                                    (total_bytes_to_read as f64) / 1000000.0
                                                );
                                                
                                            }
                                            Err(_) => {
                                                let mut observer = wrapped_observer.lock().unwrap();
                                                observer
                                                    .download_failed(user.clone(), addr.clone());
                                                println!("Error en la recepción de bytes leidos");
                                                break;
                                            }
                                        }
                                    }
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.download_finish(user.clone(), addr);
                                    //Delete temp file
                                    if compress {
                                        drop(f);
                                        if std::fs::remove_file(file_name_and_size.0).is_err() {
                                            println!("Couldn't remove temp file");
                                        }
                                    }
                                };
                            } else {
                                println!("No se pudo abrir el socket");
                            }
                        }

                        DCCAnswerType::REJECTED => {}
                    }
                }
            }
        });
    }
}

fn get_user_values() -> Result<Vec<String>, Error> {
    match env::consts::OS {
        "linux" => exec_linux(),
        "macos" => exec_macos(),
        "windows" => Ok(vec![
            "windows".to_string(),
            "generic".to_string(),
            "generic".to_string(),
        ]),
        _ => Err(Error::new(
            ErrorKind::Unsupported,
            "Sistema operativo no soportado",
        )),
    }
}

fn exec_macos() -> Result<Vec<String>, Error> {
    let hostname = match String::from_utf8(
        Command::new("hostname")
            .arg("-s")
            .output()
            .expect("hostname -s Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    let ip_dns = match String::from_utf8(
        Command::new("ipconfig")
            .arg("getifaddr")
            .arg("en0")
            .output()
            .expect("ipconfig en0 Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    let ip_net = match String::from_utf8(
        Command::new("ipconfig")
            .arg("getifaddr")
            .arg("en1")
            .output()
            .expect("ipconfig en1 Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    Ok(vec![hostname, ip_dns, ip_net])
}

fn exec_linux() -> Result<Vec<String>, Error> {
    let hostname = match String::from_utf8(
        Command::new("hostname")
            .arg("-s")
            .output()
            .expect("hostname -s Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    let ip_dns = match String::from_utf8(
        Command::new("hostname")
            .arg("-i")
            .output()
            .expect("hostname -i Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    let ip_net = match String::from_utf8(
        Command::new("hostname")
            .arg("-I")
            .output()
            .expect("hostname -I Error")
            .stdout,
    ) {
        Ok(v) => v,
        Err(e) => return Err(Error::new(ErrorKind::Unsupported, e)),
    };

    Ok(vec![hostname, ip_dns, ip_net])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn se_crea_correctamente() {
        let client = Client::new();
        assert!(client.sv_hostname.is_none());
        assert!(client.socket.is_none());
        assert!(client.channels.is_empty());
        assert!(client.channels_trying_to_join.is_empty());
    }
    #[test]
    fn se_agregan_channels_correctamente() {
        let mut client = Client::new();
        client.join_channel("Un channel".to_string());
        assert_eq!(client.channels.len(), 1);
        assert_eq!(client.channels[0].name, "Un channel".to_string());
    }

    #[test]
    fn se_obtiene_indice_de_channel_correctamente() {
        let mut client = Client::new();
        client.join_channel("Un channel".to_string());
        let i = client.index_of_channel("Un channel".to_string()).unwrap();
        assert_eq!(i, 0);
    }
    #[test]
    fn se_elimina_channel_correctamente() {
        let mut client = Client::new();
        client.join_channel("Un channel".to_string());
        client.join_channel("Otro channel".to_string());
        let i = client.index_of_channel("Otro channel".to_string()).unwrap();
        client.part_channel(i as usize);
        assert_eq!(client.channels.len(), 1);
        assert_eq!(client.channels[0].name, "Un channel".to_string());
    }

    #[test]
    fn is_in_channel_devuelve_valor_correcto() {
        let mut client = Client::new();
        client.join_channel("Un channel".to_string());
        assert!(client.is_in_channel("Un channel".to_string()));
        assert!(!client.is_in_channel("Otro channel".to_string()));
    }
    #[test]
    fn se_agrega_log_correctamente() {
        let mut client = Client::new();
        client.join_channel("Un channel".to_string());
        client.add_log_to_channel("Un channel".to_string(), "Mensaje".to_string());
        assert_eq!(
            client
                .get_log_from_channel("Un channel".to_string())
                .unwrap()[0],
            "Mensaje".to_string()
        );
    }
    #[test]
    fn se_agregan_trying_to_join_channels_correctamente() {
        let mut client = Client::new();
        client.add_trying_to_join_channel("Channel".to_string());
        assert_eq!(client.channels_trying_to_join.len(), 1);
        assert_eq!(client.channels_trying_to_join[0], "Channel".to_string());
    }

    #[test]
    fn se_elimina_trying_to_join_channel_correctamente() {
        let mut client = Client::new();
        client.add_trying_to_join_channel("Channel".to_string());
        client.add_trying_to_join_channel("Channel2".to_string());
        client.remove_trying_to_join_channel("Channel".to_string());
        assert_eq!(client.channels_trying_to_join.len(), 1);
        assert_eq!(client.channels_trying_to_join[0], "Channel2".to_string());
    }
    #[test]
    fn is_trying_to_join_channel_devuelve_valor_correcto() {
        let mut client = Client::new();
        client.add_trying_to_join_channel("Channel".to_string());
        assert!(client.is_trying_to_join_channel("Channel".to_string()));
        assert!(!client.is_trying_to_join_channel("Otro channel".to_string()));
    }
}
