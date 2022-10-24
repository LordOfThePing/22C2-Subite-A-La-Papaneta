use std::net::TcpStream;
use std::sync::Arc;

#[derive(Clone)]
pub struct ClientInfo {
    pub username: Option<String>,
    pub hostname: Option<String>,
    pub servername: Option<String>,
    pub realname: Option<String>,
    pub nickname: Option<String>,
    pub password: Option<String>,
    pub oper: bool,
    pub stream: Arc<TcpStream>
}
impl ClientInfo {
    pub fn new(stream: Arc<TcpStream>) -> Self {
        Self {
            nickname: None,
            hostname: None,
            servername: None,
            realname: None,
            username: None,
            password: None,
            oper: false, 
            stream
        }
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
        realname: String) {
        self.username = Some(username);
        self.hostname = Some(hostname);
        self.servername = Some(servername);
        self.realname = Some(realname);
    }

    pub fn get_password(&self) -> Option<String> {
        self.password.as_ref().map(|p| p.to_string())
    }

    pub fn get_nickname(&self) -> Option<String> {
        self.nickname.as_ref().map(|n| n.to_string())
    }

    pub fn set_operator(&mut self) {
        self.oper = true; 
    }

    pub fn unset_operator(&mut self) {
        self.oper = false; 
    }

}

