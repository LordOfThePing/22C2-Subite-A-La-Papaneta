use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Oper {
    pub username: String,
    pub password: String,
}

impl CommandType for Oper {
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
                //Si no esta logeado que no pueda mandar oper.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Si me llega de un server ?!?
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                //Notese que es seguro hacer el unwrap.
                let client = client_repository
                    .get_client_mut_by_nickname(connection.con_name.clone().unwrap())?;
                if let (Some(nick), Some(pass)) = (client.get_nickname(), client.get_password()) {
                    if pass == self.password && nick == self.username {
                        return Ok(vec![client.set_operator()]);
                    }
                }

                Ok(vec![cr::err_passwdmismatch()])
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
