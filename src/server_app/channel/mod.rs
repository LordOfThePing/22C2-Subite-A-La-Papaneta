
use super::client_info::ClientInfo;
use crate::{command_result::{self as cr, CommandResult}};
//use crate::server_app::channel::mode::Mode;

pub struct Channel {
    pub name: String,
    pub clients: Vec<ClientInfo>,
    pub topic: Option<String>,
    pub user_limit: Option<u32>,
    pub oper: Vec<ClientInfo>,
    invitations: Vec<String>,
    key: Option<String>,
    banmask: Vec<String>,
    whitelist: Vec<ClientInfo>,
    private: bool,
    secret: bool,
    invite_only: bool,
    moderated: bool,
    topic_settable_by_op_only: bool,
    receive_outside_messages: bool, 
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
            banmask: vec![],
            whitelist: vec![],
            oper: vec![first_user.clone()],
            private: false,
            invite_only: false,
            moderated: false,
            topic_settable_by_op_only: false,
            invitations: vec![],
            secret: false,
            receive_outside_messages: false, 
        }
    }

    pub fn set_topic(&mut self, topic: Option<String>, client_name: String) -> CommandResult{
        match self.topic_settable_by_op_only {
            true => {
                if self.is_oper(client_name){
                    self.topic = topic;    
                    cr::ok()
                } else {
                    cr::err_chanoprivsneeded(self.name.clone())
                }
            }
            false => {
                if self.is_client(client_name){
                    self.topic = topic;    
                    cr::ok()
                } else {
                    cr::err_notonchannel(self.name.clone())
                }
            }
        }
    }
    

    pub fn join_client(&mut self, user: &ClientInfo, key: Option<String>) -> CommandResult {

        let nickname = match user.get_nickname(){
            Some(nick) => nick,
            None => return cr::err_nonickname(),
        };

        if let Some(cr) = self.validate_join(nickname.clone(), key) {
            return cr; 
        } else {
            if self.clients.is_empty(){
                self.add_oper(nickname.clone());
            }
            if let Some(index) = self.invitations.iter().position(|x| *x == nickname) {
                self.invitations.remove(index); 
            }
            self.add_client(user)
        }
    }
    
    pub fn validate_join(&self, nickname: String, key: Option<String>) -> Option<CommandResult> {

        for bm in self.banmask.clone() {
            if nickname.contains(&bm) {
                return Some(cr::err_bannedfromchan(self.name.clone()));
            } 
        }

        if self.invite_only && !self.invitations.contains(&nickname){
            return Some(cr::err_inviteonlychan(self.name.clone()));
        } 
        
        if key != self.key {
            return Some(cr::err_badchannelkey(self.name.clone())); 
        }

        if let Some(lim) = self.user_limit {
            if lim <= self.clients.len() as u32{
                return Some(cr::err_channelisfull(self.name.clone()));
            }
        }


        None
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

    pub fn update_mode(&mut self, operation: char, flag: char, arg: Option<String>, requestor: String) -> Vec<CommandResult> {

        if !String::from("-+").contains(operation) {
            return vec![cr::err_unknownmode(operation.to_string())]; 
        }

        match (flag, self.is_oper(requestor), arg) {
            ('o', true, Some(a)) => {
                match operation {
                    '+' => {
                        return vec![self.add_oper(a)];
                    }, 
                    _ => {
                        return vec![self.remove_oper(a)];
                    },
                }; 
            },
            ('o', true, None) => {
                return vec![cr::err_needmoreparams("MODE".to_string())]; 
            },
            ('p', true, _) => {
                self.set_private(operation == '+'); 
            }
            ('s', true, _) => {
                self.set_secret(operation == '+');
            }
            ('i', true, _) => {
                self.set_invite_only(operation == '+'); 
            }
            ('t', true, _) => {
                self.set_topic_change_oper_only(operation == '+');
            }
            ('n', true, _) => {
                self.set_outside_msg(operation == '+'); 
            }
            ('m', true, _) => {
                self.set_moderated(operation == '+');
            }
            ('l', true, Some(a)) => {                    
                self.set_limit(
                    match operation {
                    '+'=> Some(a.parse::<i32>().unwrap() as u32), 
                    _ => None,
                    }
                ); 
            }, 
            ('l', true, None) => {                    
                return vec![cr::err_needmoreparams("MODE".to_string())]; 
            }
            ('b', true, Some(a)) => {
                match operation {
                    '+' => {
                        return vec![self.set_banmask(a)];
                    } 
                    _ => {
                        return vec![self.remove_banmask(a)];
                    } 
                }
            },
            ('b', true, None) => {
                return self.list_banmask(); 
            }
            ('v', true, Some(a)) => {
                match operation {
                    '+' => {
                        return vec![self.add_nick_to_whitelist(a)];
                    } 
                    _ => {
                        return vec![self.remove_nick_from_whitelist(a)];
                    } 
                }
            }
            ('v', true, None) => {
                return vec![cr::err_needmoreparams("MODE".to_string())]; 
            }
            ('k', true, Some(a)) => {        
                return vec![self.set_key(match operation {
                    '+' => Some(a), 
                    _ => None
                })]; 
            }
            ('k', true, None) => {        
                return vec![cr::err_needmoreparams("MODE".to_string())]; 
            }
            (c, false, _) if String::from("opsitnmlbvk").contains(c) => {
                return vec![cr::err_chanoprivsneeded(self.name.clone())]; 
            },
            (c, _, _) => {
                return vec![cr::err_unknownmode(c.to_string())]; 
            },

        }
        vec![cr::ok()] 
    }

    pub fn list_modes(&mut self) -> Vec<CommandResult> {
        let mut modes = String::new(); 

        if self.private {
            modes = format!("{modes}p"); 
        }
        if self.secret {
            modes = format!("{modes}s"); 
        }
        if self.invite_only {
            modes = format!("{modes}i"); 
        }
        if self.topic_settable_by_op_only {
            modes = format!("{modes}t"); 
        }
        if self.receive_outside_messages {
            modes = format!("{modes}n")
        }
        if self.moderated {
            modes = format!("{modes}m");
        }
        if self.key.is_some() {
            modes = format!("{modes}k"); 
        }
        if let Some(n) = self.user_limit {
            modes = format!("{modes} l{n}");
        }
        if modes == String::new(){
            modes = format!("No modes assigned."); 
        }
        vec![cr::rpl_channelmodeis(self.name.clone(), modes)] 
    }

    fn is_oper(&mut self, nick: String) -> bool {
        self.oper.iter().position(|x| x.get_nickname() == Some(nick.clone())).is_some()
    }
    fn is_client(&mut self, nick: String) -> bool {
        self.clients.iter().position(|x| x.get_nickname() == Some(nick.clone())).is_some()
    }
    fn is_in_whitelist(&mut self, nick: String) -> bool {
        self.whitelist.iter().position(|x| x.get_nickname() == Some(nick.clone())).is_some()
    }
    fn add_oper(&mut self, nick: String) -> CommandResult {
        let client; 
        if let Some(index) = self.clients.iter().position(|x| x.get_nickname() == Some(nick.clone())) {
            client = match self.clients.get(index){
                Some(c) => c.clone(), 
                None => {
                    return cr::err_nosuchnick(nick);
                }, 
            };
        } else { 
            return cr::err_nosuchnick(nick);
        }

        if !self.is_oper(nick) {
            self.oper.push(client.clone()); 
        }
        cr::ok()
    }

    fn remove_oper(&mut self, nick: String) -> CommandResult{

        if let Some(index) = self.oper.iter().position(|x| x.get_nickname() == Some(nick.clone())) {
            self.oper.remove(index); 
        } else {
            return cr::err_nosuchnick(nick)
        }
        cr::ok()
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
    fn set_key(&mut self, value: Option<String>) -> CommandResult{
        if self.key.is_none(){
            self.key = value;
            cr::ok()
        } else {
            cr::err_keyset(self.name.clone())
        }
    }
    fn set_banmask(&mut self, bm: String) -> CommandResult{
        if !self.banmask.contains(&bm) {
            self.banmask.push(bm); 
        } 
        cr::ok()
    }
    fn remove_banmask(&mut self, bm: String) -> CommandResult{
        if let Some(index) = self.banmask.iter().position(|x| *x == bm) {
            self.banmask.remove(index); 
        } else {
            return cr::err_notonchannel(self.name.clone()); 
        }
        cr::ok()
    }
    fn add_nick_to_whitelist(&mut self, nick: String) -> CommandResult{
        let client; 
        if let Some(index) = self.clients.iter().position(|x| x.get_nickname() == Some(nick.clone())) {
            client = match self.clients.get(index){
                Some(c) => c.clone(), 
                None => {
                    return cr::err_nosuchnick(nick);
                }, 
            };
        } else { 
            return cr::err_nosuchnick(nick);
        }

        if !self.is_in_whitelist(nick) {
            self.whitelist.push(client); 
        }
        cr::ok()
        
    }
    fn remove_nick_from_whitelist(&mut self, nick: String) -> CommandResult{
        if let Some(index) = self.whitelist.iter().position(|x| x.get_nickname() == Some(nick.clone())) {
            self.whitelist.remove(index); 
        } else {
            return cr::err_nosuchnick(nick); 
        }
        cr::ok()
    }

    fn set_outside_msg(&mut self, value: bool){
        self.receive_outside_messages = value; 
    }

    fn list_banmask(&self) -> Vec<CommandResult> {
        let mut ret: Vec<CommandResult> = vec![]; 

        for bm in self.banmask.clone() {
            ret.push(cr::rpl_banlist(self.name.clone(), bm))
        }
        
        ret.push(cr::rpl_endofbanlist(self.name.clone()));
        ret
    }
}

pub fn is_channel(name: String) -> bool {
    name.starts_with('#') || name.starts_with('&')
}
