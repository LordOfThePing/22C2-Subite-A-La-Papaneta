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
pub struct Nick {
    pub prefix: Option<String>,
    pub nickname: String,
    pub hopcount: Option<u8>,
}

impl CommandType for Nick {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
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
                //Si no esta logeado
                let mut result = vec![];
                match connection.con_pass {
                    None => {
                        result.push(cr::err_nopassword());
                    }
                    Some(_) => {
                        connection.set_con_name(self.nickname.clone());
                        result.push(cr::ok());
                    }
                }
                Ok(result)
            }
            ConnectionType::Server => {
                //Si llega un nick de un server ni idea.
                //Usuario nuevo en la red
                //Lo agregas a tu repo de clientes
                println!("###########################################################");
                println!("Adding {} to known nicknames", self.nickname);
                println!("###########################################################");
                Ok(vec![])
            }
            ConnectionType::User => {
                //Ya esta logeado el usuario, quiere cambiar el nick.
                Ok(vec![cr::err_nopassword()])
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
