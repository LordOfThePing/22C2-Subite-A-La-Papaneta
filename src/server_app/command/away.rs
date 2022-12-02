use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Away {
    pub prefix: Option<String>,
    pub message: String,
}

impl CommandType for Away {
    fn server_expects_response(&self) -> bool {
        false
    }

    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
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
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut results = vec![];
                let client =
                clients.get_client_mut_by_nickname(self.prefix().unwrap())?;

                if client.get_away_msg().is_some() {
                    client.set_away_msg(None);
                    results.push(cr::rpl_unaway());
                } else {
                    client.set_away_msg(Some(self.message.clone()));
                    results.push(cr::rpl_nowaway());
                }  

                Ok(results)
            }
            ConnectionType::User => {
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut results = vec![];
                //Es seguro hacer unwrap
                let client =
                    clients.get_client_mut_by_nickname(connection.con_name.clone().unwrap())?;
                if client.get_away_msg().is_some() {
                    client.set_away_msg(None);
                    results.push(cr::rpl_unaway());
                } else {
                    client.set_away_msg(Some(self.message.clone()));
                    results.push(cr::rpl_nowaway());
                }
            
                Ok(results)
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
