use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub struct CtcpConnection {
    pub user: String,
    pub stream: Arc<Mutex<TcpStream>>,
    pub log: Vec<String>, //Podria cambiar en el futuro
}
impl CtcpConnection {
    pub fn new(user: String, stream: Arc<Mutex<TcpStream>>) -> CtcpConnection {
        CtcpConnection { user, stream, log: vec![]}
    }
    pub fn add_to_log(&mut self, message: String) {
        self.log.push(message);
    }
    pub fn get_log(&self) -> &Vec<String> {
        //El log podria ser la direc de un archivo de txt.
        &self.log
    }
}