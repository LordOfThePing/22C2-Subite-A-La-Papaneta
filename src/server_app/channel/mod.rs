mod mode;

use super::client_info::ClientInfo;
use crate::{command_result::{self as cr, CommandResult}};
//use crate::server_app::channel::mode::Mode;

pub struct Channel {
    pub name: String,
    pub clients: Vec<ClientInfo>,
    pub topic: Option<String>,
    pub user_limit: Option<u32>,
    pub oper: Vec<String>,
    invitations: Vec<String>,
    key: Option<String>,
    banmask: Option<String>,
    whitelist: Vec<String>,
    private: bool,
    secret: bool,
    invite_only: bool,
    moderated: bool,
    topic_settable_by_op_only: bool,
}

impl Channel {
    pub fn new(name: String, first_user: &ClientInfo, key: Option<String>) -> Channel {
        let clients = vec![first_user.clone()];
        Channel {
            name,
            clients,
            key,
            topic: None,
            //mode: Mode::default_mode(),
            user_limit: None,
            banmask: None,
            whitelist: vec![],
            oper: vec![first_user.get_nickname().unwrap()],
            private: false,
            invite_only: false,
            moderated: false,
            topic_settable_by_op_only: false,
            invitations: vec![],
            secret: false,
        }
    }

    pub fn is_oper(&self, nickname: String) -> bool {
        self.oper.contains(&nickname)
    }

    pub fn set_topic(&mut self, topic: Option<String>, client_name: String) -> CommandResult{
        match self.topic_settable_by_op_only {
            true => {
                if self.oper.contains(&client_name){
                    self.topic = topic;    
                    cr::ok()
                } else {
                    cr::err_chanoprivsneeded(self.name.clone())
                }
            }
            false => {
                self.topic = topic;
                cr::ok()
            }
        }
    }

    pub fn add_oper(&mut self, value: String) {
        if !self.oper.contains(&value){
            self.oper.push(value)
        }
    }
    pub fn remove_oper(&mut self, value: String) {
        if self.oper.contains(&value){
            self.oper.push(value)
        }
    }

    pub fn join_client(&mut self, user: &ClientInfo, key: Option<String>) -> CommandResult {
        let llave = match self.key.clone() {
            None => "NULL".to_string(),
            Some(x) => x,
        };
        let llaveusuario = match key.clone() {
            None => "NULL".to_string(),
            Some(x) => x,
        };
        println!("{}", self.name.clone() + " " + &llave + " " + &llaveusuario);

        let nickname = match user.get_nickname(){
            Some(nick) => nick,
            None => return cr::err_nonickname(),
        };

        if self.validate_join(nickname.clone(), key) {
            if self.clients.len() == 0{
                self.add_oper(nickname);
            }
            self.add_client(user)
        } else {
            cr::err_badchannelkey(self.name.clone())
        }
    }
    
    pub fn validate_join(&self, nickname: String, key: Option<String>) -> bool {
        let mut validated = true;
        
        if let Some(banmask) = &self.banmask{
            if nickname.contains(banmask){
                validated = false;
            }    
        }

        if self.invite_only && !self.invitations.contains(&nickname){
            validated = false;
        }
        
        if key != self.key {
            validated = false;
        }
        
        validated
    }

    pub fn add_client(&mut self, client: &ClientInfo) -> CommandResult {
        match self.clients.iter().find(|x| x.nickname == client.nickname) {
            Some(_c) => {
                //     CommandResult::Error("User ".to_string() + &client.nickname.unwrap().clone() + " already in channel " + &self.name + "\n")
            }
            None => {
                self.clients.push(client.clone());
                //CommandResult::Success("Channel ".to_string() + &self.name + " joined succesfully\n")
            }
        }
        cr::ok()
    }

    pub fn part_client(&mut self, client: &ClientInfo) -> CommandResult {
        //self.clients.swap_remove(self.clients.iter().position(|&c| c == client).unwrap());
        if let Some(pos) = self
            .clients
            .iter()
            .position(|c| c.nickname == client.nickname)
        {
            self.clients.swap_remove(pos);
            cr::ok()
        } else {
            cr::err_notonchannel(self.name.clone())
        }
    }

    pub fn visible_to(&self, nickname: String) -> bool{
        self.user_in_channel(nickname.clone()) || self.invitations.contains(&nickname)
           || !self.secret
    }

    pub fn is_private(&self) -> bool {
        self.private
    }
    pub fn is_secret(&self) -> bool {
        self.secret
    }

    pub fn list_nicknames(&self) -> CommandResult {
        let mut nicknames = vec![];
        for user in &self.clients {
            if let Some(nick) = user.get_nickname() {
                nicknames.push(nick.clone());
            };
        }
        cr::rpl_namreply(self.name.clone(), nicknames)
    }

    pub fn list(&self, req_nickname: String) -> Option<CommandResult> {
        let topic = match &self.topic {
            Some(t) => t.clone(),
            None => "<<No Topic>>".to_string(),
        };

        let mut mode = "".to_string();
        if self.is_secret(){
            mode += "secret"
        }
        if self.is_private(){
            if mode.len() > 0 {
                mode += ", ";    
            }
            mode += "private";
        }
        if mode.len() == 0{
            mode = "visible".to_string();
        }
        
        //List Normally
        if self.user_in_channel(req_nickname){
            return Some(cr::rpl_list(self.name.clone(), mode, topic))
        } else {
            //Don't list channel
            if self.is_secret(){    
                None  
            } //Hide Topic
            else if self.is_private(){
                Some(cr::rpl_list(self.name.clone(), mode, "".to_string()))
            } //List Normally
            else {                        
                Some(cr::rpl_list(self.name.clone(), mode, topic))
            }
        }
    }

    pub fn show_topic(&mut self) -> CommandResult {
        match &self.topic {
            None => cr::rpl_notopic(self.name.clone()),
            Some(t) => cr::rpl_topic(self.name.clone(), t.clone()),
        }
    }

    pub fn user_in_channel(&self, nickname: String) -> bool {
        for user in &self.clients {
            if let Some(nick) = user.get_nickname() {
                if nick == nickname {
                    return true;
                }
            };
        }
        false
    }

    pub fn is_empty(&self) -> bool {
        self.clients.is_empty()
    }

    pub fn update_mode(&mut self, operation: String, flag: String, arg: String) {
        let flag = flag.as_str();
        match flag {
            "o" => {
                if operation == "+"{
                    self.add_oper(arg);
                } else {
                    self.remove_oper(arg);
                }
            }
            "p" => {
                let value = operation == "+";
                self.set_private(value);
                println!("private set to {value} | {}", self.private);
            }
            "s" => {
                let value = operation == "+";
                self.set_secret(value);
            }
            "i" => {
                let value = operation == "+";
                self.set_invite_only(value);
            }
            "t" => {
                let value = operation == "+";
                self.set_topic_change_oper_only(value);
            }
            "n" => {
                // // //
            }
            "m" => {
                let value = operation == "+";
                self.set_moderated(value);
            }
            "l" => {
                let value = match operation == "+"{
                    true => {
                        let my_int = arg.parse::<i32>().unwrap();
                        Some(my_int as u32)}

                    false => None,
                };
                    
                self.set_limit(value);
            }
            "b" => {
                let value = match operation == "+"{
                    true => Some(arg),
                    false => None,
                };
                self.set_banmask(value);

            }
            "v" => {
                if operation == "+"{
                    self.add_nick_to_whitelist(arg);
                } else {
                    self.remove_nick_from_whitelist(arg);
                }
            }
            "k" => {
                let value = match operation == "+"{
                    true => Some(arg),
                    false => None,
                };
        
                self.set_key(value);
            }

            _ => {},
        }
    }

    fn set_private(&mut self, value: bool){
        self.private = value;
        self.secret = false;
        self.invite_only = false;
    }

    fn set_secret(&mut self, value: bool){
        self.secret = value;
        self.private = false;
        self.invite_only = false;
    }

    fn set_invite_only(&mut self, value: bool){
        self.invite_only = value;
        self.private = false;
        self.secret = false;
        
    }
    fn set_topic_change_oper_only(&mut self, value: bool){
        self.topic_settable_by_op_only = value;
    }
    fn set_moderated(&mut self, value: bool){
        self.moderated = value;
    }
    fn set_limit(&mut self, value: Option<u32>){
        self.user_limit = value;
    }
    fn set_key(&mut self, value: Option<String>){
        self.key = value;
    }
    fn set_banmask(&mut self, value: Option<String>){
        self.banmask = value;
    }
    fn add_nick_to_whitelist(&mut self, value: String){
        if !self.whitelist.contains(&value){
            self.whitelist.push(value);
        }
    }
    fn remove_nick_from_whitelist(&mut self, value: String){
        for i in 0..self.whitelist.len(){
            if self.whitelist.get(i).unwrap() == value.as_str(){
                self.whitelist.remove(i);
                break;
            }
        }
    }
}

pub fn is_channel(name: String) -> bool {
    name.starts_with('#') || name.starts_with('&')
}
