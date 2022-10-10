use std::fs::read_to_string;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

use crate::bnfparser::parse;
use crate::utils::tokenizer;
use crate::client_info::ClientInfo;

pub struct Server {
    pub addresses: Vec<String>,
}

impl Server {
    pub fn new(filepath: String) -> Server {
        let addresses = Self::server_setup(filepath).unwrap();
        Server { addresses }
    }

    pub fn server_setup(filepath: String) -> std::io::Result<Vec<String>> {
        let config_file_name = filepath;

        let file_content = read_to_string(config_file_name)
            .expect("Error de lectura")
            .replace('\r', "");
        let tokens = tokenizer(file_content, '\n');
        let mut token_aux;
        let mut ip = "127.0.0.1".to_string();
        let mut ports: Vec<String> = vec!["7878".to_string()];
        for token in tokens {
            token_aux = tokenizer(token, '=');
            let key = token_aux[0].as_str();
            match key {
                "IP" => {
                    ip = token_aux[1].clone();
                }
                "PORTS" => {
                    let ports_aux = token_aux[1].clone();
                    ports = tokenizer(ports_aux, ',');
                }
                &_ => {}
            }
        }
        let mut addresses: Vec<String> = vec![];
        for port in ports {
            let address = format!("{}:{}", ip, port);
            addresses.push(address);
        }
        Ok(addresses)
    }

    pub fn server_run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let listener = TcpListener::bind(&self.addresses[0])?;
        let mut clients_info: Vec<Arc<Mutex<ClientInfo>>> = vec![];
        //Por cada cliente que se quiere conectar al servidor, si se conecta con exito se imprime por pantalla
        //conexion establecida. Sin embargo, las procesa 1 a 1.

        let ptr_to_self = Arc::new(self);
        // let ptr_to_self = Arc::new(self);

        let mut threads: Vec<JoinHandle<_>> = vec![];

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let mut _new_client = ClientInfo {
                        username: None,
                        nickname: None,
                        password: None,
                    };
                    let new_client_mutex = Arc::new(Mutex::new(_new_client));
                    clients_info.push(new_client_mutex.clone());

                    let server = ptr_to_self.clone();
                    let handler = thread::spawn(move || {
                        match server.handle_client(stream, new_client_mutex) {
                            Ok(()) => {
                                println!("Cliente cerro la conexion exitosamente.")
                            }
                            Err(e) => {
                                println!("Cliente cerro la conexion. {:?}", e);
                            }
                        }
                    });
                    threads.push(handler);
                }
                Err(_) => {
                    println!("Fallo la conexion")
                }
            }
        }
        for handler in threads {
            handler.join().unwrap();
        }
        Ok(())
    }

    pub fn handle_client(
        &self,
        stream: TcpStream,
        client_info: Arc<Mutex<ClientInfo>>,
    ) -> std::io::Result<()> {
        let mut socket = stream.try_clone()?;
        let reader = BufReader::new(stream);
        let lines = reader.lines();
        // iteramos las lineas que recibimos de nuestro cliente
        for line in lines {
            let read = line?;
            println!("Recibido: {:?}", read);
            let result = parse(read).client(client_info.clone()).execute();
            socket.write_all(result.to_string().as_bytes())?;
        }
        Ok(())
    }
}
