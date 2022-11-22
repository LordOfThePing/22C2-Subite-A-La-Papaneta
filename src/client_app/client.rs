//! Se conecta mediante TCP a la dirección asignada por argv.
//! Lee lineas desde stdin y las manda mediante el socket.
use crate::command_result as cr;
use super::client_view_controller::ClientViewController;
use super::observer::Observer;
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::io::{Error, ErrorKind};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;
use crate::client_app::channel::Channel;

pub struct Client {
    // username: String,
    // nickname: String,
    pub sv_hostname: Option<String>,
    pub socket: Option<TcpStream>,
    pub channels: Vec<Channel>,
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
        }
    }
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

    pub fn join_channel(&mut self, channel: String) {
        self.channels.push(Channel::new(channel));
    }
    pub fn is_in_channel(&self, channel: String) -> bool {
        self.channels.iter().any(|e| e.name == channel)
    }
    pub fn index_of_channel(&self, channel: String) -> Option<i32> {
        for (idx, c) in self.channels.iter().enumerate() {
            if &c.name == &channel {
                return Some(idx as i32);
            }
        }
        None
    }
    pub fn add_log_to_channel(&mut self, channel: String, message: String){
        match self.channels.iter_mut().find(|c| c.name == channel){
            None => {}
            Some(c) => {
                c.add_to_log(message)
            }
        }
    }
    pub fn part_channel(&mut self, index: usize) {
        self.channels.remove(index);
    }
    pub fn get_log_from_channel(&self, channel: String) -> Option<&Vec<String>> {
        match self.channels.iter().find(|c| c.name == channel){
            None => {
                None
            }
            Some(c) => {
                Some(c.get_log())
            }
        }
    }
    pub fn listen(
        &self,
        wrapped_observers: Vec<Arc<Mutex<ClientViewController>>>,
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
                                for wrapped_observer in wrapped_observers.clone() {
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.on_notify(line.clone());
                                }
                            }
                            Err(e) => {
                                println!("Se corto la conexion: {:?}", e);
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
}
