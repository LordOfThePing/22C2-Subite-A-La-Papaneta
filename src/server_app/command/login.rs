use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Login {
    pub nickname: String,
    pub password: String,
    pub realname: Option<String>,
}



impl CommandType for Login {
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
                if client.get_nickname().is_some() & client.get_password().is_some() {
                    if client.get_nickname().unwrap() == self.nickname && client.get_password().unwrap() == self.password{                        return Ok(vec![cr::ok()]);
                    }
                }
                
                Ok(vec![client.login(
                    self.nickname.clone(),
                    self.password.clone(),
                    self.realname.clone(),
                )])
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}