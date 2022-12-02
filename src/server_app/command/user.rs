use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_info::ClientInfo;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub prefix: Option<String>,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
}

impl CommandType for User {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado y me llega un mensaje user lo logeo y agrego a client info.
                if connection.con_name.is_none() {
                    return Ok(vec![cr::err_nonickname()]);
                }
                if connection.con_pass.is_none() {
                    return Ok(vec![cr::err_nopassword()]);
                }
                //Creo un nuevo client info.
                let sender_client = connection.sender_client.clone();
                let mut new_client = ClientInfo::new(sender_client);
                new_client.set_password(connection.con_pass.clone());
                new_client.set_nickname(connection.con_name.clone());
                let result = new_client.set_username(
                    self.username.clone(),
                    self.hostname.clone(),
                    self.servername.clone(),
                    self.realname.clone(),
                );
                if result == cr::ok() {
                    let mut clients = client_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                    clients.add_client(new_client);
                    connection.con_type = ConnectionType::User;
                }
                Ok(vec![result])
            }
            ConnectionType::Server => {
                //Si me lo manda un server wasu wasol (Por ahora le dejamos eso)
                println!("###########################################################");
                println!("Adding the following information to {}:", self.prefix.clone().unwrap());
                println!("username: {}", self.username);
                println!("hostname: {}", self.hostname);
                println!("servername: {}", self.servername);
                println!("realname: {}", self.realname);
                println!("###########################################################");
                Ok(vec![])
            }
            ConnectionType::User => {
                //Si un user ya logeado me manda un user le digo que ya se registro
                Ok(vec![cr::err_alreadyregistred()])
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
