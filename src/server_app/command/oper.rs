use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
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
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut client_repository = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        let client = client_repository.get_client_mut_by_id(client_id)?;
        match (client.get_nickname(), client.get_password()) {
            (Some(nick), Some(pass)) => {
                if pass == self.password && nick == self.username {
                    client.set_operator();
                    return Ok(vec![cr::ok()]);
                }
            }
            _ => {}
        }

        Ok(vec![cr::err_passwdmismatch()])
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
