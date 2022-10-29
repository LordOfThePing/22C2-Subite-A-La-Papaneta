use crate::server_lib::Server;
use std::{sync::{Arc, Mutex}, any::Any};

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<i32>,
}

impl Command {
    pub fn execute(&self, server: Arc<Mutex<Server>>) -> CommandResult {
        match &self.client_id {
            Some(c_id) => self.executable.execute(server, *c_id),
            _ => CommandResult::Error("No client for command\n".to_string()),
        }
    }

    pub fn set_client(&mut self, client_id: i32) -> &mut Self {
        match self.client_id {
            None => self.client_id = Some(client_id),
            Some(_c) => {
                println!("Cannot replace client id\n")
            }
        }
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
    pub message: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NoCMD {
    pub error_message: Option<String>
}


pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult;
    fn as_any(&self) -> &dyn Any;
}

impl CommandType for Pass {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        //server.set_client_password(client_id, Some(self.password.clone()))
        CommandResult::Success("a\n".to_string())
    }

    fn as_any(&self) -> &dyn Any{
        self
    }

}

impl CommandType for Nick {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        //server.set_client_nickname(client_id, self.nickname.clone())
        CommandResult::Success("a\n".to_string())
    }
}
impl CommandType for PrivMsg {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        CommandResult::Success("a\n".to_string())
        //server.send_message_to_receivers(self.receivers.clone(), self.message.clone())
    }

    fn as_any(&self) -> &dyn Any{
        self
    }
}

impl CommandType for User {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_client_username(
                client_id,
                self.prefix.clone(),
                self.username.clone(),
                self.hostname.clone(),
                self.servername.clone(),
                self.realname.clone())   
    }

    fn as_any(&self) -> &dyn Any{
        self
    }
}

impl CommandType for Oper {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: usize) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_operator(client_id, self.user.clone(), self.password.clone())

    }
    fn as_any(&self) -> &dyn Any{
        self
    }
}

impl CommandType for Quit {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        CommandResult::Success(format!("{:?}\n", &self))
    }
    fn as_any(&self) -> &dyn Any{
        self
    }
}
impl CommandType for PrivMsg {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
        server.lock().unwrap().send_message_to_receivers(self.receivers.clone(), self.message.clone())

    }
    fn as_any(&self) -> &dyn Any{
        self
    }
}
impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        CommandResult::Success("Not Implemented\n".to_string())
    }
    fn as_any(&self) -> &dyn Any{
        self
    }
}

