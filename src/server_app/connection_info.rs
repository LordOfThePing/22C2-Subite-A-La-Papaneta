use crate::server_app::client_handler::ServerResponse;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub sender_client: Arc<Mutex<Sender<ServerResponse>>>,
    pub con_type: ConnectionType,
    pub con_name: Option<String>,
    pub con_pass: Option<String>,
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ConnectionType {
    NotLogged,
    Server,
    User,
}
//Necesitamos la pipe hacia la conexion para poder enviar respuestas en caso de que sea un cliente
//O rebrodcastear mensajes en caso de que sea un server.

impl ConnectionInfo {
    pub fn new(sender_client: Sender<ServerResponse>) -> ConnectionInfo {
        ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sender_client)),
            con_type: ConnectionType::NotLogged,
            con_name: None,
            con_pass: None,
        }
    }
    pub fn set_password(&mut self, password: String) {
        self.con_pass = Some(password);
    }
    pub fn set_con_name(&mut self, name: String) {
        self.con_name = Some(name);
    }
    pub fn set_con_type(&mut self, con_type: ConnectionType) {
        self.con_type = con_type;
    }
}
