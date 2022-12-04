use super::CommandType;
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::repository::channel_repository;
use crate::server_app::repository::client_repository::{self, ThreadSafeClientRepo};
use crate::server_app::repository::connection_repository::{self, ThreadSafeConnectionRepo};
use crate::server_app::server_lib::{SharedChannelRepo, SharedConnectionRepo, SharedServerRepo};
use crate::server_app::utils::bnfgenerator;
use crate::{
    command_result::{CommandResult, self as cr},
    server_app::server_lib::{Server, SharedClientRepo},
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    pub prefix: Option<String>,
    pub quit_message: Option<String>,
}

impl CommandType for Quit {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        
        println!("->>>{:?}", self);
        let connection = connections.get_connection_by_id(connection_id)?.clone();
        drop(connections);

        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un away.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                let (nickname, quit_message) = match (self.prefix.clone(), self.quit_message.clone()){
                    (Some(nickname), Some(msg)) => (nickname, msg),
                    _ => return Ok(vec![cr::err_needmoreparams("QUIT".to_string())])
                };
                
                let mut sv = server
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                
                let result = sv.quit_user(nickname, quit_message.clone())?;
                
                (Ok(vec![result]),
                    bnfgenerator::quit_msg(&self.prefix.clone().unwrap(), &quit_message))
            }
            ConnectionType::User => {
                let nickname = connection.con_name.clone().unwrap();
                let msg = match &self.quit_message {
                    Some(m) => m.clone(),
                    None => nickname.clone(),
                };
                
                let mut sv = server
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                
                let result = sv.quit_user(nickname.clone(), msg)?;
                let quit_message = match &self.quit_message {
                    Some(msg) => msg.clone(),
                    None => "".to_string(),
                };

                let mut connection_r_lock = connection_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
            
                connection_r_lock.remove_by_name(nickname)?;
                drop(connection_r_lock);
                
                (Ok(vec![result]),
                    bnfgenerator::quit_msg(&connection.con_name.clone().unwrap(), &quit_message))
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
        .read()
        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
        
        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && matches!(connection.con_type, ConnectionType::Server){
                continue;
            }
            
            let sender = server.sender_client.lock()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            sender.send(ServerResponse::Message(broadcast_msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
        }
        result
        
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
