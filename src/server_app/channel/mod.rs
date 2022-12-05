//! Channels used by clients to join and chat
use super::client_info::ClientInfo;
use crate::{command_result::{self as cr, CommandResult}};
//use crate::server_app::channel::mode::Mode;

/// Structure that handles the functional requirements of a channel
///
/// All functions that return one or many CommandResults are called by their corresponding Command structure
///
/// to carry out the execution of that command.
///
/// e.g.:
///
/// The "List" structure in the command module, which contains the logic of the LIST command,
///
/// calls on every channel that it considers fit the function channel.list() and handles its result.
pub struct Channel {
    pub name: String,
    pub clients: Vec<ClientInfo>,
    pub topic: Option<String>,
    pub user_limit: Option<u32>,
    pub oper: Vec<String>,
    invitations: Vec<String>,
    pub key: Option<String>,
    banmask: Vec<String>,
    whitelist: Vec<String>,
    private: bool,
    secret: bool,
    invite_only: bool,
    moderated: bool,
    topic_settable_by_op_only: bool,
    receive_outside_messages: bool, 
}


impl Channel {
    /// When a channel is created, the user that created it becomes an operator in it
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
            oper: vec![first_user.get_nickname().unwrap()],
            private: false,
            invite_only: false,
            moderated: false,
            topic_settable_by_op_only: false,
            invitations: vec![],
            secret: false,
            receive_outside_messages: false, 
        }
    }

    /// To change a channel's topic the user requesting the change must be in the channel.
    ///
    /// Aditionally, if the channel is in mode "topic settable by channel operator only",
    ///
    /// the user requesting the change must be an operator.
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
    
    /// To join a user to the channel, it must be valid; this is done internally by calling validate_join()
    pub fn join_client(&mut self, user: &ClientInfo, key: Option<String>) -> CommandResult {

        let nickname = match user.get_nickname(){
            Some(nick) => nick,
            None => return cr::err_nonickname(),
        };

        if let Some(cr) = self.validate_join(nickname.clone(), key) {
            cr 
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

    /// a client requesting a JOIN cmd is valid if it meets all the requirements:
    ///
    /// -the key it provides matches the one set on the channel
    ///
    /// -was invited if channel is invite-only
    ///
    /// -was not previously banned from the channel
    ///
    /// -the channel hasn't reached its user limit yet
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
    pub fn update_client_name(&mut self, old_name: String, new_name: String) {
        for mut client in self.clients.iter_mut(){
            if client.nickname == Some(old_name.clone()){
                client.nickname = Some(new_name.clone());
            }
        }
        self.whitelist = self.whitelist.clone().into_iter().map(|nick| if nick == old_name.clone() { new_name.clone()}else{nick}).collect();
        self.oper = self.oper.clone().into_iter().map(|nick| if nick == old_name.clone() { new_name.clone()}else{nick}).collect();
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
            self.remove_nick_from_whitelist(client.get_nickname().unwrap());
            
            if self.oper.len() == 1 && self.clients.len() > 1 {
                if let Some(c) = self.clients.clone().into_iter().find(|c| c.get_nickname() != client.get_nickname()){
                    self.add_oper(c.get_nickname().unwrap());
                    self.remove_oper(client.get_nickname().unwrap());
                    self.clients.swap_remove(pos);
                }
            } else if self.clients.len() == 1{
                self.clients = vec![];
                self.whitelist = vec![];
                self.oper = vec![];
            }          

            println!("{:?}", self.oper);
            cr::ok()
        } else {
            self.remove_oper(client.get_nickname().unwrap());
            println!("{:?}", self.oper);
            cr::err_notonchannel(self.name.clone())
        }
    }

    /// only channel operators are allowed to kick users
    pub fn kick_user(&mut self, client: &ClientInfo, requestor_name: String, _comment: Option<String>) -> CommandResult {
        //self.clients.swap_remove(self.clients.iter().position(|&c| c == client).unwrap());
        if ! self.is_oper(requestor_name){
            
            cr::err_chanoprivsneeded(self.name.clone())

        }else if self.is_oper(client.get_nickname().unwrap()){
            cr::err_nosuchnick(client.get_nickname().unwrap())
        
        }else if let Some(_pos) = self
            .clients
            .iter()
            .position(|c| c.nickname == client.nickname)
        {
            self.part_client(client);

            cr::ok()
        } else {
            cr::err_notonchannel(self.name.clone())
        }
    }

    pub fn user_can_talk(&self, nickname: &str) -> bool{
        
        (self.user_in_channel(nickname.to_string()) || self.receive_outside_messages)  &&
            !self.is_moderated() || (self.is_oper(nickname.to_string()) || self.is_in_whitelist(nickname.to_string()))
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

    ///Called during the execution of a NAMES command
    pub fn list_nicknames(&self) -> CommandResult {
        let mut nicknames = vec![];
        for user in &self.clients {
            if let Some(nick) = user.get_nickname() {
                nicknames.push(nick.clone());
            };
        }
        cr::rpl_namreply(self.name.clone(), nicknames)
    }

    ///Called during the execution of a LIST command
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
            if !mode.is_empty() {
                mode += ", ";    
            }
            mode += "private";
        }
        if mode.is_empty(){
            mode = "visible".to_string();
        }
        
        //List Normally
        if self.user_in_channel(req_nickname){
            Some(cr::rpl_list(self.name.clone(), mode, topic))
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

    pub fn get_topic(&self) -> Option<String>{
        self.topic.clone()
    } 
    pub fn is_invite_only(&self) -> bool{
        self.invite_only
    }
    pub fn is_topic_only_oper(&self) -> bool{
        self.topic_settable_by_op_only
    }
    pub fn is_moderated(&self) -> bool{
        self.moderated
    }
    pub fn get_limit(&self) -> Option<u32>{
        self.user_limit
    }
    pub fn get_banmask(&self) -> Vec<String> {
        self.banmask.clone()
    }
    pub fn get_whitelist(&self) -> Vec<String> {
        self.whitelist.clone()
    }
    pub fn show_topic(&self, requester: String) -> CommandResult {
        if !self.user_in_channel(requester) && (self.secret || self.private) {
            cr::err_notonchannel(self.name.clone())
        } else {
            match &self.topic {
                None => cr::rpl_notopic(self.name.clone()),
                Some(t) => cr::rpl_topic(self.name.clone(), t.clone()),
            }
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

    pub fn update_mode(&mut self, operation: char, flag: char, arg: Option<String>) -> Vec<CommandResult> {

        if !String::from("-+").contains(operation) {
            return vec![cr::err_unknownmode(operation.to_string())]; 
        }

        match (flag, arg){
            ('o', Some(nickname)) => {
                if operation == '+'{
                    self.add_oper(nickname);
                } else {
                    self.remove_oper(nickname);
                }
            }
            ('p', _) => {
                let value = operation == '+';
                self.set_private(value);
                println!("private set to {value} | {}", self.private);
            }
            ('s', _) => {
                let value = operation == '+';
                self.set_secret(value);
            }
            ('i', _) => {
                let value = operation == '+';
                self.set_invite_only(value);
            }
            ('t', _) => {
                let value = operation == '+';
                self.set_topic_change_oper_only(value);
            }
            ('n', _) => {
                let value = operation == '+';
                self.set_outside_msg(value);
            }
            ('m', _) => {
                let value = operation == '+';
                self.set_moderated(value);
            }
            ('l', Some(limit)) => {
                let value = match operation == '+'{
                    true => {
                        let my_int = limit.parse::<i32>().unwrap();
                        Some(my_int as u32)}

                    false => None,
                };  
                self.set_limit(value);
            }
            ('b', Some(mask)) => {
                self.set_banmask(mask);

            }
            ('v', Some(nick)) => {
                if operation == '+'{
                    self.add_nick_to_whitelist(nick);
                } else {
                    self.remove_nick_from_whitelist(nick);
                }
            }
            ('k', key) => {
                self.set_key(key);
            }

            _ => {},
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
            modes = "No modes assigned.".to_string(); 
        }
        vec![cr::rpl_channelmodeis(self.name.clone(), modes)] 
    }

    pub fn invite(&mut self, nick: String) {
        self.invitations.push(nick);
    }

    pub fn is_oper(&self, nick: String) -> bool {
        self.oper.iter().any(|x| x.clone() == nick.clone())
    }
    fn is_client(&self, nick: String) -> bool {
        self.clients.iter().any(|x| x.get_nickname() == Some(nick.clone()))
    }
    fn is_in_whitelist(&self, nick: String) -> bool {
        self.whitelist.iter().any(|x| x.clone() == nick.clone())
    }
    pub fn add_oper(&mut self, nick: String) -> CommandResult {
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
            self.oper.push(client.get_nickname().unwrap()); 
        }
        cr::ok()
    }

    fn remove_oper(&mut self, nick: String) -> CommandResult{

        if let Some(index) = self.oper.iter().position(|x| x.clone() == nick.clone()) {
            if self.oper.len() > 1 {
                self.oper.remove(index); 
                cr::ok()
            } else {
                cr::err_cannotsendtochan(self.name.clone())
            }
        } else {
            cr::err_nosuchnick(nick)
        }
    }

    
    fn set_private(&mut self, value: bool){
        println!("PRIVATE");
        self.private = value;
    }

    fn set_secret(&mut self, value: bool){
        println!("SECRET");
        self.secret = value;
    }

    fn set_invite_only(&mut self, value: bool){
        self.invite_only = value;        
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
    fn _remove_banmask(&mut self, bm: String) -> CommandResult{
        if let Some(index) = self.banmask.iter().position(|x| *x == bm) {
            self.banmask.remove(index); 
        } else {
            return cr::err_notonchannel(self.name.clone()); 
        }
        cr::ok()
    }
    fn add_nick_to_whitelist(&mut self, nick: String) -> CommandResult{
        if !self.is_in_whitelist(nick.clone()) {
            self.whitelist.push(nick); 
        }
        cr::ok()
        
    }
    fn remove_nick_from_whitelist(&mut self, nick: String) -> CommandResult{
        if let Some(index) = self.whitelist.iter().position(|x| x.clone() == nick.clone()) {
            self.whitelist.remove(index); 
        } else {
            return cr::err_nosuchnick(nick); 
        }
        cr::ok()
    }

    fn set_outside_msg(&mut self, value: bool){
        self.receive_outside_messages = value; 
    }

    fn _list_banmask(&self) -> Vec<CommandResult> {
        let mut ret: Vec<CommandResult> = vec![]; 

        for bm in self.banmask.clone() {
            ret.push(cr::rpl_banlist(self.name.clone(), bm))
        }
        
        ret.push(cr::rpl_endofbanlist(self.name.clone()));
        ret
    }
}

/// Validates if a string refers to a channel, for which it must begin with either '#' or '&'
pub fn is_channel(name: String) -> bool {
    name.starts_with('#') || name.starts_with('&')
}


#[cfg(test)]
mod test{
    use crate::{server_app::client_info::ClientInfo, server_app::channel::Channel};
    use crate::command_result as cr;


    #[test]
    fn banned_client_wont_be_validated(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
        
        channel.set_banmask("user".to_string());
    
        assert_eq!(
            channel.validate_join("user1".to_string(), None),
            Some(cr::err_bannedfromchan("#channel1".to_string()))
        );
    }
    
    #[test]
    fn wrong_key_wont_be_validated(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("JOHN".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("john".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
        let channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("Japan".to_string()));
    
        assert_eq!(
            channel.validate_join("user2".to_string(), Some("pinguino".to_string())),
            Some(cr::err_badchannelkey("#channel1".to_string()))
        );
    }
    
    #[test]
    fn topic_only_changable_by_opers_in_mode_t(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let client2 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Peters".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 0,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
        
        channel.join_client(&client2, None);
        channel.update_mode('+', 't', None);
        
        channel.set_topic(Some("new_topic".to_string()), "user2".to_string());
        
        assert!(!channel.is_oper("user2".to_string()));
        
        assert_eq!(
            channel.get_topic(),
            None
        );
        
        assert!(channel.is_oper("user1".to_string()));
        channel.set_topic(Some("new_topic".to_string()), "user1".to_string());
        
        assert_eq!(
            channel.get_topic(),
            Some("new_topic".to_string())
        );
    }
    
    #[test]
    fn if_last_oper_leaves_random_client_is_set_as_oper(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let client2 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Peters".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 0,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
        
        channel.join_client(&client2, None);
        
        assert!(!channel.is_oper("user2".to_string()));
        
        channel.part_client(&client1);
        
        assert!(channel.is_oper("user2".to_string()));
    }
    
    
    #[test]
    fn last_oper_cant_quit_oper_priv(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
    
        
        assert!(channel.is_oper("user1".to_string()));
        
        channel.remove_oper("user1".to_string());
        
        assert!(channel.is_oper("user1".to_string()));
    }
    
    
    
    #[test]
    fn cant_join_to_full_channel(){
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let client2 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Peters".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 0,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
    
    
        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
        
        assert_eq!(1,channel.clients.len());
        channel.update_mode('+', 'l', Some(1.to_string()));
        channel.join_client(&client2, None);
        assert_eq!(1,channel.clients.len());
        
    }

    #[test]
    fn can_speak_works_on_moderated_channel(){
        let client1 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };

        let client2 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };

        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
        channel.add_client(&client2);
        channel.set_moderated(true);

        assert!(channel.user_can_talk("user1"));
        assert!(!channel.user_can_talk("user2"));

        channel.add_nick_to_whitelist("user2".to_string());
        assert!(channel.user_can_talk("user2"));
                    
    }

    #[test]
    fn can_speak_works_on_closed_channel(){
        let client1 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };

        let client2 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };

        let mut channel = Channel::new(
            "#channel1".to_string(),
            &client1,
            None);
            channel.set_outside_msg(false);
            
        assert!(!channel.user_can_talk("user2"));
        
        channel.add_client(&client2);
        
        println!("{} {} {}",channel.moderated, channel.receive_outside_messages, channel.user_in_channel("user2".to_string()));
        assert!(channel.user_can_talk("user2"));
                    
    }
}