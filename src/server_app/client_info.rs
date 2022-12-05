//! Structure used to model a client that connects to a server
use crate::command_result::{self as cr, CommandResult};

use super::client_handler::ServerResponse;
use super::utils::tokenizer;
use fmt::Write;
use std::fmt;
use std::fs;
use std::fs::{read_to_string};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub filepath: String,
    pub username: Option<String>,
    pub hostname: Option<String>,
    pub servername: Option<String>,
    pub adyacent_servername: Option<String>,
    pub realname: Option<String>,
    pub nickname: Option<String>,
    pub password: Option<String>,
    //pub stream: Arc<TcpStream>,
    pub sender_client: Option<Arc<Mutex<Sender<ServerResponse>>>>,
    pub oper: bool,
    pub active: bool,
    pub channels_joined: u32,
    pub invisible: bool,
    pub receives_notices: bool, 
    pub receives_wallops: bool, 
    pub away_msg: Option<String>,
    pub quit_msg: Option<String>,
}
impl ClientInfo {
    pub fn new(sender_client: Arc<Mutex<Sender<ServerResponse>>>) -> Self {
        Self {
            nickname: None,
            hostname: None,
            servername: None,
            adyacent_servername: None,
            realname: None,
            username: None,
            password: None,
            filepath: "file/login.csv".to_string(),
            sender_client: Some(sender_client),
            oper: false,
            active: true,
            channels_joined: 0,
            quit_msg: None,
            invisible: false,
            receives_notices: true, 
            receives_wallops: true,
            away_msg: None,
        }
    }

    fn write_oper_in_file(
        &mut self,
        nickn: String,
        pass: String,
        usern: String,
        servn: String,
        hostn: String,
        realn: String) -> CommandResult {
        let file_content = match fs::read_to_string(&self.filepath) {
            Ok(r) => r, 
            Err(e) => {
                return cr::err_readerror(e.to_string()); 
            }
        }; 
        let mut write_content = String::new(); 

        let mut login_flag = false; 
        for line in file_content.lines() {
            if line.matches(';').count() != 6 {
                return cr::err_invalidloginfile(line.to_string());
            }
            let mut tokens = tokenizer(line.to_string(), ';');
            if tokens.len() == 6 {
                tokens.push(String::new()); 
            }
            if tokens[0] == nickn && tokens[2] == pass {
                if !login_flag {
                    match writeln!(
                        &mut write_content,
                        "{};{};{};{};{};{};+o",
                        nickn,
                        usern,
                        pass,
                        hostn,
                        servn,
                        realn
                    ) {
                        Ok(()) => {
                            login_flag = true; 
                        }, 
                        Err(e) => {
                            return cr::err_writeerror(e.to_string()); 
                        }
                    };
                } else {
                    return cr::err_invalidloginfile(line.to_string()); 
                }
            }
            else if tokens[0] == nickn && 
                    tokens[2] != pass {
                return cr::err_passwdmismatch(); 
            }
            else {
                match writeln!(
                    &mut write_content,
                    "{};{};{};{};{};{};{}",
                    tokens[0], tokens[1], tokens[2], tokens[3], tokens[4], tokens[5], tokens[6]
                ) {
                    Ok(()) => {}
                    Err(e) => {
                        return cr::err_writeerror(e.to_string());
                    }
                };
            }
        }
        if !login_flag {
            return cr::err_invalidloginfile("not found".to_string());
        }
        match fs::write(&self.filepath, write_content) {
            Ok(()) => {
                self.username = Some(usern);
                self.hostname = Some(hostn);
                self.servername = Some(servn);
                self.realname = Some(realn);

                cr::ok()
            }
            Err(e) => cr::err_writeerror(format!("Error en escritura: {}", e)),
        }
    }
    pub fn change_nickname(&mut self, new_nick: String) -> CommandResult{
        //Es seguro hacer unwraps() ya que si un usuario quiere cambiar su nickname ya logeo.
        let file_content = read_to_string(self.filepath.clone())
            .expect("Error de lectura")
            .replace('\r', "");
        let tokens = tokenizer(file_content, '\n');
        let mut new_file_content: String = String::new();
        for token in tokens{
            let mut token_aux = tokenizer(token, ';');
            if token_aux[0] == new_nick{
                //Ya existia el nick
                return cr::err_nicknameinuse(new_nick);
            }else if token_aux[0] == self.nickname.clone().unwrap(){
                token_aux[0] = new_nick.clone();
            }
            new_file_content.push_str(&format!{"{};{};{};{};{};{};\n",token_aux[0],token_aux[1],token_aux[2],token_aux[3],token_aux[4],token_aux[5]});
        }

        match fs::write(self.filepath.clone(), new_file_content){
            Ok(()) => {
                self.nickname = Some(new_nick);
                cr::ok()
            }
            Err(e) => cr::err_writeerror(format!("Error en escritura: {}", e))
        }
    }

    fn write_in_file(
        &mut self,
        nickn: String,
        pass: String,
        usern: String,
        servn: String,
        hostn: String,
        realn: String,
    ) -> CommandResult {
        let file_content = match fs::read_to_string(&self.filepath) {
            Ok(r) => r,
            Err(e) => {
                return cr::err_readerror(e.to_string());
            }
        };
        let mut write_content = String::new();

        let mut login_flag = false;
        for line in file_content.lines() {
            if line.matches(';').count() != 6 {
                return cr::err_invalidloginfile(line.to_string());
            }
            let tokens = tokenizer(line.to_string(), ';');

            if tokens[0] == nickn && tokens[2] == pass {
                if !login_flag {
                    match writeln!(
                        &mut write_content,
                        "{};{};{};{};{};{};{}",
                        nickn,
                        usern,
                        pass,
                        hostn,
                        servn,
                        realn,
                        match tokens.len() {
                            6 => "",
                            _ => "+o",
                        }
                    ) {
                        Ok(()) => {
                            login_flag = true;
                        }
                        Err(e) => {
                            return cr::err_writeerror(e.to_string());
                        }
                    };
                } else {
                    return cr::err_invalidloginfile(line.to_string());
                }
            } else if tokens[0] == nickn && tokens[2] != pass {
                return cr::err_nicknameinuse(nickn);
            } else {
                match writeln!(
                    &mut write_content,
                    "{};{};{};{};{};{};{}",
                    tokens[0],
                    tokens[1],
                    tokens[2],
                    tokens[3],
                    tokens[4],
                    tokens[5],
                    match tokens.len() {
                        7 => tokens[6].clone(),
                        _ => "".to_string(),
                    }
                ) {
                    Ok(()) => {}
                    Err(e) => {
                        return cr::err_writeerror(e.to_string());
                    }
                };
            }
        }
        if !login_flag {
            match writeln!(
                &mut write_content,
                "{};{};{};{};{};{};{}",
                nickn,
                usern,
                pass,
                hostn,
                servn,
                realn,
                match self.oper {
                    true => "+o",
                    false => "",
                }
            ) {
                Ok(()) => {}
                Err(e) => {
                    return cr::err_writeerror(e.to_string());
                }
            };
        }
        match fs::write(&self.filepath, write_content) {
            Ok(()) => {
                self.username = Some(usern);
                self.hostname = Some(hostn);
                self.servername = Some(servn);
                self.realname = Some(realn);

                cr::ok()
            }
            Err(e) => cr::err_writeerror(format!("Error en escritura: {}", e)),
        }
    }

    fn write_user(
        &mut self,
        usern: String,
        hostn: String,
        servn: String,
        realn: String,
    ) -> CommandResult {
        self.write_in_file(
            match self.nickname.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nopassword();
                }
            },
            match self.password.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
            usern,
            servn,
            hostn,
            realn,
        )
    }

    fn write_oper(&mut self) -> CommandResult {
        self.write_oper_in_file(
            match self.nickname.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nopassword();
                }
            },
            match self.password.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
            match self.username.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
            match self.servername.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
            match self.hostname.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
            match self.realname.clone() {
                Some(s) => s,
                None => {
                    return cr::err_nonickname();
                }
            },
        )
    }

    pub fn set_nickname(&mut self, desired_nickname: Option<String>) {
        self.nickname = desired_nickname;
    }

    pub fn set_password(&mut self, desired_password: Option<String>) {
        self.password = desired_password;
    }

    pub fn set_username(
        &mut self,
        username: String,
        hostname: String,
        servername: String,
        realname: String,
    ) -> CommandResult {
        self.write_user(username, hostname, servername, realname)
    }

    pub fn get_password(&self) -> Option<String> {
        self.password.clone()
    }
    pub fn get_hostname(&self) -> Option<String> {
        self.hostname.clone()
    }
    pub fn get_servername(&self) -> Option<String> {
        self.servername.clone()
    }
    pub fn get_ady_servername(&self) -> Option<String> {
        self.adyacent_servername.as_ref().map(|p| p.to_string())
    }
    pub fn get_realname(&self) -> Option<String> {
        self.realname.clone()
    }

    pub fn get_nickname(&self) -> Option<String> {
        self.nickname.clone()
    }

    pub fn get_username(&self) -> Option<String> {
        self.username.clone()
    }

    pub fn set_operator(&mut self) -> CommandResult {
        match self.oper {
            true => cr::rpl_youreoper(),
            false => {
                self.oper = true;
                self.write_oper()
            }
        }
    }

    pub fn unset_operator(&mut self) {
        self.oper = false;
    }

    pub fn is_valid(&self) -> bool {
        self.password.is_some() && self.nickname.is_some() && self.active
    }
    pub fn is_invisible(&self) -> bool {
        self.invisible
    }

    pub fn has_info(&self) -> bool {
        self.username.as_ref().is_some()
            && self.hostname.as_ref().is_some()
            && self.servername.as_ref().is_some()
            && self.realname.as_ref().is_some()
    }

    pub fn soft_delete(&mut self) {
        self.active = false;
    }

    pub fn set_quit_msg(&mut self, msg: String) {
        self.quit_msg = Some(msg);
    }
    pub fn set_away_msg(&mut self, msg: Option<String>) {
        self.away_msg = msg;
    }
    pub fn get_away_msg(&self) -> Option<String> {
        self.away_msg.as_ref().map(|n| n.to_string())
    }
    pub fn get_username_info(&self) -> String {
        if self.username.as_ref().is_some()
            && self.hostname.as_ref().is_some()
            && self.servername.as_ref().is_some()
            && self.realname.as_ref().is_some()
        {
            format!(
                "ip1: {} ip2: {} hostname: {} realname: {}",
                self.username.as_ref().unwrap(),
                self.hostname.as_ref().unwrap(),
                self.servername.as_ref().unwrap(),
                self.realname.as_ref().unwrap()
            )
        } else {
            format!("ERROR IN USER @{}\n", self.nickname.as_ref().unwrap())
        }
    }

    pub fn is_operator(&self) -> bool {
        self.oper
    }

    /// Updates the users mode in response to a MODE command
    pub fn update_mode(&mut self, operation: char, flag: char) -> CommandResult{
        match (flag, self.oper) {
            ('i', true) => self.invisible = operation == '+',
            ('s', true) => self.receives_notices = operation == '+',
            ('w', true) => self.receives_wallops = operation == '+',
            ('o', true) => self.oper = operation == '+',
            (_, true) => {
                return cr::err_umodeunknownflag(); 
            }
            (_, false) => {
                return cr::err_noprivileges();
            } 
        }
        cr::ok()
    }

    pub fn list_modes(&mut self) -> CommandResult {
        let mut modes = String::new(); 

        if self.invisible {
            modes = format!("{modes}i"); 
        }
        if self.receives_notices{
            modes = format!("{modes}s"); 
        }
        if self.receives_wallops {
            modes = format!("{modes}w"); 
        }
        if self.oper {
            modes = format!("{modes}o"); 
        }
        cr::rpl_umodeis(modes)
    }

    /// returns a query with the users information in response to a WhoIs command
    pub fn whois(&mut self) -> Vec<CommandResult>{ 
        let mut ret: Vec<CommandResult> = vec![];

        let nick = match self.nickname.clone() {
            Some(n) => n, 
            None => {
                return ret; 
            }
        }; 


        if let (Some(a), Some(b), Some(c), Some(d)) = 
                (self.nickname.clone(), self.username.clone(), self.hostname.clone(), self.realname.clone()) {
            ret.push(cr::rpl_whoisuser(a,b,c,d));
        }

        if let Some(s) = self.servername.clone() {
            ret.push(cr::rpl_whoisserver(nick.clone(), s, "".to_string()));
        }

        if self.oper {
            ret.push(cr::rpl_whoisoperator(nick.clone()));
        }

        if let Some(a) = self.away_msg.clone() {
            ret.push(cr::rpl_away(nick, a));
        }

        ret
    }
}
