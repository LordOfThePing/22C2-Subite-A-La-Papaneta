use super::client_handler::ServerResponse;
use fmt::Write;
use std::fmt;
use std::fs;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub filepath: String,
    pub username: Option<String>,
    pub hostname: Option<String>,
    pub servername: Option<String>,
    pub realname: Option<String>,
    pub nickname: Option<String>,
    pub password: Option<String>,
    pub stream: Arc<TcpStream>,
    pub sender_client: Arc<Mutex<Sender<ServerResponse>>>,
    pub oper: bool,
    pub active: bool,
    pub away_msg: Option<String>,
    pub quit_msg: Option<String>,
}
impl ClientInfo {
    pub fn new(stream: Arc<TcpStream>, sender_client: Sender<ServerResponse>) -> Self {
        Self {
            nickname: None,
            hostname: None,
            servername: None,
            realname: None,
            username: None,
            password: None,
            stream,
            filepath: "file/login.csv".to_string(),
            sender_client: Arc::new(Mutex::new(sender_client)),
            oper: false,
            active: true,
            away_msg: None,
            quit_msg: None,
        }
    }

    fn write_user(&mut self) -> Result<(), String> {
        let mut file_content = fs::read_to_string(&self.filepath).expect("Error de lectura");

        writeln!(
            &mut file_content,
            "{};{};{};{};{};{};",
            self.nickname.as_ref().unwrap(),
            self.username.as_ref().unwrap(),
            self.password.as_ref().unwrap(),
            self.hostname.as_ref().unwrap(),
            self.servername.as_ref().unwrap(),
            match self.realname.as_ref() {
                Some(c) => c,
                None => "",
            }
        )
        .unwrap();
        fs::write(&self.filepath, file_content).expect("Error en escritura");
        Ok(())
    }

    fn write_oper(&mut self) -> Result<(), String> {
        let mut file_content = fs::read_to_string(&self.filepath).expect("Error de lectura");

        writeln!(
            &mut file_content,
            "{};{};{};{};{};{};+o",
            self.nickname.as_ref().unwrap(),
            self.username.as_ref().unwrap(),
            self.password.as_ref().unwrap(),
            self.hostname.as_ref().unwrap(),
            self.servername.as_ref().unwrap(),
            match self.realname.as_ref() {
                Some(c) => c,
                None => "",
            }
        )
        .unwrap();
        fs::write(&self.filepath, file_content).expect("Error en escritura");
        Ok(())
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
    ) {
        self.username = Some(username);
        self.hostname = Some(hostname);
        self.servername = Some(servername);
        self.realname = Some(realname);

        self.write_user().unwrap();
    }

    pub fn get_password(&self) -> Option<String> {
        self.password.as_ref().map(|p| p.to_string())
    }

    pub fn get_nickname(&self) -> Option<String> {
        self.nickname.as_ref().map(|n| n.to_string())
    }

    pub fn get_username(&self) -> Option<String> {
        self.username.as_ref().map(|n| n.to_string())
    }

    pub fn set_operator(&mut self) {
        self.oper = true;
        self.write_oper().unwrap();
    }

    pub fn unset_operator(&mut self) {
        self.oper = false;
    }

    pub fn is_valid(&self) -> bool {
        self.password.is_some() && self.nickname.is_some() && self.active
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
    pub fn get_away_msg(&self) -> Option<String>{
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

    pub fn is_operator(&mut self) -> bool {
        self.oper
    }
}
