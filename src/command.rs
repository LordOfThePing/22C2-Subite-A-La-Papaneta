pub mod command_result;

use crate::channel::Channel;
use crate::server_lib::Server;
use command_result::CommandResult;
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<i32>,
}

impl Command {
    pub fn execute(&self, server: Arc<Mutex<Server>>) -> CommandResult {
        match &self.client_id {
            Some(c_id) => self.executable.execute(server, *c_id),
            _ => CommandResult::Code(command_result::ERR_NULL_CLIENT),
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
pub struct Join {
    pub channels: Vec<String>,
    pub keys: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub channels: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    pub channels: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct List {
    pub channels: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NoCMD {
    pub error_message: Option<String>,
}

pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult;
    fn as_any(&self) -> &dyn Any;
}

impl CommandType for Pass {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_client_password(client_id, Some(self.password.clone()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Nick {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        server
            .lock()
            .unwrap()
            .set_client_nickname(client_id, self.nickname.clone())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl CommandType for PrivMsg {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        server.lock().unwrap().send_message_to_receivers(
            self.receivers.clone(),
            self.message.clone(),
            client_id,
        )
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

//por ahora solo funciona joinear de a un canal por comando
impl CommandType for Join {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        let client = server
            .lock()
            .unwrap()
            .clients
            .lock()
            .unwrap()
            .get_client_by_id(client_id)
            .unwrap()
            .clone();
        let server_channels = &mut server.lock().unwrap().channels;
        for i in 0..self.channels.len() {
            let key = if self.keys.is_empty() || self.keys.len() <= i + 1 {
                None
            } else {
                Some(self.keys[i].clone())
            };
            for channel in &mut *server_channels {
                if channel.name == self.channels[i] {
                    return channel.join_client(client.clone(), key.clone());
                }
            }
            //if channel doesn't exist, create it
            server_channels.push(Channel::new(
                self.channels[i].clone(),
                client.clone(),
                key.clone(),
            ));
            return CommandResult::Code(command_result::join::ERR_NOSUCHCHANNEL);
            //CommandResult::Success("Channel ".to_string() + &self.channels[i] + " created succesfully\n")
        }
        //No se parsearon canales?
        CommandResult::Code(command_result::join::ERR_NEEDMOREPARAMS)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

//por ahora solo funciona abandonar de a un canal por comando
impl CommandType for Part {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        for channel in &self.channels {
            return server
                .lock()
                .unwrap()
                .remove_client_from_channel(channel.to_string(), client_id);
        }
        //No se parsearon canales?
        CommandResult::Code(command_result::part::ERR_NEEDMOREPARAMS)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Names {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        server.lock().unwrap().show_names(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for List {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        server.lock().unwrap().list_channels(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for User {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        server.lock().unwrap().set_client_username(
            client_id as usize,
            self.prefix.clone(),
            self.username.clone(),
            self.hostname.clone(),
            self.servername.clone(),
            self.realname.clone(),
        )
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Oper {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> CommandResult {
        server.lock().unwrap().set_operator(
            client_id as usize,
            self.user.clone(),
            self.password.clone(),
        );
        CommandResult::Code(command_result::oper::OK)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Quit {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        CommandResult::Code(command_result::quit::OK)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
} /*
  impl CommandType for PrivMsg {
      fn execute(&self, server: Arc<Mutex<Server>>, _client_id: usize) -> CommandResult {
          server.lock().unwrap().send_message_to_receivers(self.receivers.clone(), self.message.clone())

      }
      fn as_any(&self) -> &dyn Any{
          self
      }
  }*/
impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: i32) -> CommandResult {
        // match &self.error_message {
        //     Some(e) => CommandResult::Error(e.clone()),
        //     None => CommandResult::Error("No Error Msg\n".to_string()) //debugging
        // }
        CommandResult::Code(command_result::nocmd::ERR_UNKNOWNCMD)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
