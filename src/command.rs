pub mod command_result;

//use crate::channel::Channel;
use crate::server_lib::Server;
use command_result::{self as cr, CommandResult};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<i32>,
}

impl Command {
    pub fn execute(&self, server: Arc<Mutex<Server>>) -> Vec<CommandResult> {
        match &self.client_id {
            Some(c_id) => self.executable.execute(server, *c_id),
            _ => vec![cr::err_noclient()],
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
    pub error_code: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub receivers: Vec<String>,
    pub message: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Who {
    pub matchname: Option<String>,
    pub oper: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WhoIs {
    pub nickmask: Vec<String>,
    pub server: Option<String>,
}

pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult>;
    fn as_any(&self) -> &dyn Any;
}

impl CommandType for Pass {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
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

impl CommandType for Join {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        let mut results = vec![];

        for i in 0..self.channels.len() {
            let key = if self.keys.is_empty() || self.keys.len() <= i {
                None
            } else {
                Some(self.keys[i].clone())
            };
            results.extend(server.lock().unwrap().add_client_to_channel(
                self.channels[i].clone(),
                key.clone(),
                client_id,
            ));
        }
        results
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Part {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        let mut results = vec![];
        for channel in &self.channels {
            results.push(
                server
                    .lock()
                    .unwrap()
                    .remove_client_from_channel(channel.to_string(), client_id),
            );
        }
        results
        //No se parsearon canales?
        //cr::err_needmoreparams("PART".to_string())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Names {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: i32) -> Vec<CommandResult> {
        server.lock().unwrap().show_names(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for List {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_id: i32) -> Vec<CommandResult> {
        server.lock().unwrap().list_channels(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for User {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        server.lock().unwrap().set_operator(
            client_id as usize,
            self.user.clone(),
            self.password.clone(),
        );
        vec![cr::ok()]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Quit {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        let mut sv = server.lock().unwrap();
        let msg = match &self.quit_message {
            Some(m) => m.clone(),
            None => sv
                .clients
                .lock()
                .unwrap()
                .get_client_by_id(client_id)
                .unwrap()
                .get_nickname()
                .unwrap(),
        };
        vec![sv.quit_user(client_id as usize, msg)]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_id: i32) -> Vec<CommandResult> {
        // match &self.error_message {
        //     Some(e) => CommandResult::Error(e.clone()),
        //     None => CommandResult::Error("No Error Msg\n".to_string()) //debugging
        // }
        vec![cr::err_unknowncommand()]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Notice {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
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

impl CommandType for Who {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        vec![server.lock().unwrap().who_command(
            client_id as usize,
            self.matchname.clone(),
            self.oper,
        )]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for WhoIs {
    fn execute(&self, server: Arc<Mutex<Server>>, client_id: i32) -> Vec<CommandResult> {
        vec![server.lock().unwrap().who_is_command(
            client_id as usize,
            self.nickmask.clone(),
            self.server.clone(),
        )]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
