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
pub struct List {
    pub channels: Option<Vec<String>>,
}

impl CommandType for List {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar list.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Sabra dios
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let client_nickname = match connection.con_name.clone() {
                    Some(nickname) => nickname,
                    None => {
                        return Ok(vec![cr::err_nonickname()]);
                    }
                };

                let mut results = vec![cr::rpl_liststart()];
                let channel_repository = channel_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

                for channel in channel_repository.as_iter() {
                    if let Some(res) = channel.list(client_nickname.clone()) {
                        results.push(res);
                    }
                }
                results.push(cr::rpl_listend());
                Ok(results)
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
