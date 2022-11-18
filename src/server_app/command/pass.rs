use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    pub password: String,
}

impl CommandType for Pass {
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

        let mut results = vec![];
        let client = clients.get_client_mut_by_id(client_id)?;
        client.set_password(Some(self.password.clone()));
        results.push(cr::ok());
        Ok(results)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
