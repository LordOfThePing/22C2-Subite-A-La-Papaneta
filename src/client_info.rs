use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct ClientInfo {
    pub username: Option<String>,
    pub nickname: Option<String>,
    pub password: Option<String>,
    pub stream: Arc<TcpStream>,
    pub sender_client: Arc<Mutex<Sender<String>>>,
}
impl ClientInfo {
    pub fn new(stream: Arc<TcpStream>, sender_client: Sender<String>) -> Self {
        Self {
            nickname: None,
            username: None,
            password: None,
            stream,
            sender_client: Arc::new(Mutex::new(sender_client)),
        }
    }
    pub fn set_nickname(&mut self, desired_nickname: Option<String>) {
        self.nickname = desired_nickname;
    }

    pub fn set_password(&mut self, desired_password: Option<String>) {
        self.password = desired_password;
    }

    pub fn get_password(&self) -> Option<String> {
        self.password.as_ref().map(|p| p.to_string())
    }

    pub fn get_nickname(&self) -> Option<String> {
        self.nickname.as_ref().map(|n| n.to_string())
    }
}
