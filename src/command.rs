pub mod command_result;

//use crate::channel::Channel;
use crate::{server_lib::Server, client_repository::*};
use command_result::{self as cr, CommandResult};
use std::{
    any::Any,
    sync::{Arc, Mutex, RwLock},
};

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<i32>,
}
impl Command {
    pub fn execute(&self, server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>) -> Vec<CommandResult> {
        match &self.client_id {
            Some(c_id) => self.executable.execute(server, client_repository,*c_id),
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
    pub username: String,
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
    pub query: Option<String>,
    pub oper: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WhoIs {
    pub nickmask: Vec<String>,
    pub server: Option<String>,
}

pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult>;
    fn as_any(&self) -> &dyn Any;
}

impl CommandType for Pass {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                client.set_password(Some(self.password.clone()));
                vec![cr::ok()]
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Nick {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                match client.get_password(){
                    None => vec![cr::err_nopassword()],
                    Some(_) => {
                        client.set_nickname(Some(self.nickname.clone()));
                        vec![cr::ok()]
                    }
                }
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for PrivMsg {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, _client_id: i32) -> Vec<CommandResult> {
        server.lock().unwrap().show_names(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for List {
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, _client_id: i32) -> Vec<CommandResult> {
        server.lock().unwrap().list_channels(self.channels.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for User {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                if client.get_nickname().is_none(){
                    return vec![cr::err_nonickname()]
                }
                if client.get_password().is_none(){
                    return vec![cr::err_nopassword()]
                }
                client.set_username(
                    self.username.clone(),
                    self.hostname.clone(),
                    self.servername.clone(),
                    self.realname.clone(),
                );
                vec![cr::ok()]   
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Oper {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                if client.get_nickname().is_none(){
                    return vec![cr::err_nonickname()];
                }
                if client.get_password().is_none(){
                    return vec![cr::err_nopassword()];
                }
                if client.get_password().unwrap() != self.password
                    || client.get_username().unwrap() != self.username {
                    return vec![cr::err_passwdmismatch()];
                }
                client.set_operator();
                vec![cr::ok()]   
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for Quit {
    fn execute(&self, server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        let client_repository = client_repository.read().unwrap();
        let client = client_repository.get_client_by_id(client_id);
        let nickname = match client {
            None => "".to_string(),
            Some(c) => {
                match c.get_nickname(){
                    None => "".to_string(),
                    Some(n) => n,
                }
            }
        };

        drop(client_repository);
        let msg = match &self.quit_message {
            Some(m) => m.clone(),
            None => nickname,
        };
        let mut sv = server.lock().unwrap();
        vec![sv.quit_user(client_id as usize, msg)]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, _client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, _client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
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
    fn execute(&self, server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        server
            .lock()
            .unwrap()
            .who_command(client_id as usize, self.query.clone(), self.oper);
            
        let mut nicknames: Vec<String> = vec![];
        let client_repository = client_repository.read().unwrap();
        let sender_nick = client_repository.get_client_by_id(client_id)
            .unwrap()
            .get_nickname()
            .unwrap();
        
        match &self.query{
            Some(query) => {
                let filter = !(query == "*" || query == "0");
                for mut client in client_repository.as_iter() {
                    let cur_nickname = client.get_nickname().unwrap();
                    if !client.is_valid() || sender_nick == cur_nickname {
                        continue;
                    }
        
                    let oper_filter = (client.is_operator() && self.oper) || !self.oper;
                    if (filter && cur_nickname.contains(query) && oper_filter) || (!filter && oper_filter) {
                        nicknames.push(cur_nickname);
                    }
                }
            }
            None => {
                for client in client_repository.as_iter(){
                    let cur_nickname = client.get_nickname().unwrap();
                    if !client.is_valid() || sender_nick == cur_nickname {
                        continue;
                    }
                    nicknames.push(cur_nickname);
                }
            },
        }

        let mut vec = vec![];
        for nickname in nicknames {
            vec.push(cr::rpl_whoreply(nickname))
        }
        vec.push(cr::rpl_endofwho());
        vec
      
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for WhoIs {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: Arc<RwLock<Box<ThreadSafeCRepo>>>, client_id: i32) -> Vec<CommandResult> {
        let client_repository = client_repository.read().unwrap();
        let mut userinfo: Vec<String> = Vec::new();
        
        for matchname in &self.nickmask {
            let sender_nick = client_repository.get_client_by_id(client_id).unwrap()
                .get_nickname()
                .unwrap();

            for client in client_repository.as_iter() {
                let cur_nickname = client.get_nickname().unwrap();
                if !client.is_valid() || sender_nick == cur_nickname || !client.has_info() {
                    continue;
                }
                let uinfo = client.get_username_info().clone();
                if cur_nickname.contains(matchname) && !userinfo.contains(&uinfo){
                    userinfo.push(uinfo);
                }
            }
        }

        let mut vec = vec![];
        if userinfo.is_empty(){
            vec.push(cr::rpl_whoisreply("No matches found".to_string()));
        }
        for uinfo in userinfo {
            vec.push(cr::rpl_whoisreply(uinfo))
        }
        vec.push(cr::rpl_endofwhois());
        vec
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
