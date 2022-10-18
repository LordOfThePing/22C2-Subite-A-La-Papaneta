use crate::server_lib::Server;
use std::sync::{Arc, Mutex};


pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub server: Option<Arc<Mutex<Server>>>,
    pub client_id: Option<usize>,
}

impl Command {
    pub fn execute(&self) -> CommandResult {
        match (&self.server, &self.client_id) {
            (Some(sv), Some(c_id)) => self.executable.execute(sv.clone(), *c_id),
            _ => CommandResult::Error("No client for command\n".to_string()),
        }
    }

    pub fn set_client(&mut self, client_id: usize) -> &mut Self {
        match self.client_id {
            None => self.client_id = Some(client_id),
            Some(_c) => {
                println!("Cannot replace client id\n")
            }
        }
        self
    }

    pub fn set_server(&mut self, server: Arc<Mutex<Server>>) -> &mut Self {
        self.server = Some(server);
        self
    }
}

#[derive(Debug)]
pub enum CommandResult {
    Success(String),
    Error(String),
}

impl CommandResult {
    pub fn to_string(&self) -> String {
        match &self {
            CommandResult::Success(msg) => {
                format!("OK: {}", msg)
            }

            CommandResult::Error(msg) => {
                format!("Error: {}", msg)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    pub password: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Nick {
    pub prefix: Option<String>,
    pub nickname: String,
    pub hopcount: Option<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub prefix: Option<String>,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Oper {
    pub user: String,
    pub password: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    pub quit_message: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PrivMsg {
    pub receivers: Vec<String>,
    pub message: String
}

#[derive(Debug, PartialEq, Eq)]
pub struct NoCMD {}

pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult;
}

impl CommandType for Pass {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_client_password(client_id, Some(self.password.clone()));
        CommandResult::Success(String::from("Contraseña Guardada\n"))
    }
}

impl CommandType for Nick {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_client_nickname(client_id, self.nickname.clone())
    }
}

impl CommandType for User {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        CommandResult::Success(format!("{:?}\n", &self))
    }
}

impl CommandType for Oper {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        CommandResult::Success(format!("{:?}\n", &self))
    }
}

impl CommandType for Quit {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        CommandResult::Success(format!("{:?}\n", &self))
    }
}
impl CommandType for PrivMsg {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        let mut sv_aux = server.lock().unwrap();
       for receiver in &self.receivers{
           match sv_aux.get_client_by_nickname(receiver.to_string()){
               None => {}
               Some(client) => {

                    sv_aux.send_message_to_client(client.lock().unwrap().clone(), self.message.clone()).unwrap();
               }
           }
       }
        CommandResult::Success(String::from("Mensaje enviado\n"))
    }
}
impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        CommandResult::Success("Not Implemented\n".to_string())
    }
}
