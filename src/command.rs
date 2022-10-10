use std::sync::{Arc, Mutex};
use crate::client_info::ClientInfo;

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client: Option<Arc<Mutex<ClientInfo>>>,
}

impl Command {
    pub fn execute(&self) -> CommandResult{
        match &self.client {
            Some(c) => {
                self.executable.execute(c)
            }
            None => {
                CommandResult::Error("No client for command\n".to_string())
            }
        }
    }

    pub fn client(&mut self, client: Arc<Mutex<ClientInfo>>) -> &Self{
        self.client = Some(client);
        self
    }
}

#[derive(Debug)]
pub enum CommandResult {
    Success(String),
    Error(String),
}

impl CommandResult {
    pub fn to_string(&self) -> String{
        match &self {
            CommandResult::Success(msg) => {
                format!("OK: {}", msg).to_string()        
            }

            CommandResult::Error(msg) => {
                format!("Error: {}", msg).to_string()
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
pub struct NoCMD {}


pub trait CommandType {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>) -> CommandResult;
}

impl CommandType for Pass {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        let mut client = client.lock().unwrap();
        client.password = Some(self.password.clone());
        CommandResult::Success(String::from("Contraseña Guardada\n"))
    }
}

impl CommandType for Nick {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        let mut client = client.lock().unwrap();
        match client.password {
            Some(_) => {
                client.nickname = Some(self.nickname.clone());
                CommandResult::Success(String::from("Nickname Guardado\n"))
            }

            None => {
                CommandResult::Error(String::from("Debe executar el comando PASS primero\n"))
            }
        }
    }
}

impl CommandType for User {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        CommandResult::Success(String::from(format!("{:?}\n", &self)))
    }
}

impl CommandType for Oper {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        CommandResult::Success(String::from(format!("{:?}\n", &self)))
    }
}

impl CommandType for Quit {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        CommandResult::Success(String::from(format!("{:?}\n", &self)))
    }
}

impl CommandType for NoCMD {
    fn execute(&self, client: &Arc<Mutex<ClientInfo>>)-> CommandResult {
        CommandResult::Success(String::from("Not Implemented\n"))
    }
}
