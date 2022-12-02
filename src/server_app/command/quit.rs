use super::CommandType;
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{SharedChannelRepo, SharedConnectionRepo, SharedServerRepo};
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
            
        let connection = connections.get_connection_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un away.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                let peer_sv_name = connection.con_name.clone().unwrap();
              
                let msg = match &self.quit_message {
                    Some(m) => m.clone(),
                    None => peer_sv_name.clone(),
                };
                
                let mut sv = server
                    .lock()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                let result = sv.quit_server(peer_sv_name, msg)?;
                
                Ok(vec![result])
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
                let result = sv.quit_user(nickname, msg)?;
                Ok(vec![result])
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
