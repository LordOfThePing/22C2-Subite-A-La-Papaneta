use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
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
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        match clients.get_client_mut_by_id(client_id) {
            Err(_) => Ok(vec![cr::err_noclient()]),
            Ok(client) => {
                if client.get_nickname().is_none() {
                    return Ok(vec![cr::err_nonickname()]);
                }
                if client.get_password().is_none() {
                    return Ok(vec![cr::err_nopassword()]);
                }
                client.set_username(
                    self.username.clone(),
                    self.hostname.clone(),
                    self.servername.clone(),
                    self.realname.clone(),
                );
                Ok(vec![cr::ok()])
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
