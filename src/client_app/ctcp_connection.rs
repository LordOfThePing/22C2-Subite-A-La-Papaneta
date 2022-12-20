//! Models a chat connection with another CTCP user
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub struct CtcpConnection {
    pub user: String,
    pub stream: Arc<Mutex<TcpStream>>,
    pub log: Vec<String>,
}

#[derive(Hash, Eq, PartialEq, Debug)]
pub struct CtcpInfo {
    pub user: String,
    pub address: String,
}
impl CtcpInfo {
    pub fn new(user: String, address: String) -> CtcpInfo {
        CtcpInfo { user, address }
    }
}
impl CtcpConnection {
    pub fn new(user: String, stream: Arc<Mutex<TcpStream>>) -> CtcpConnection {
        CtcpConnection {
            user,
            stream,
            log: vec![],
        }
    }
    pub fn add_to_log(&mut self, message: String) {
        self.log.push(message);
    }
    pub fn get_log(&self) -> &Vec<String> {
        &self.log
    }
}
