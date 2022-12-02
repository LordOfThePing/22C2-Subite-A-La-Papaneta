use super::CommandType;
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::server_lib::{SharedChannelRepo, SharedConnectionRepo, SharedServerRepo};
use crate::{
    command_result::CommandResult,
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
        _connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let client_repository = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = client_repository.get_client_by_id(client_id)?;
        let nickname = match client.get_nickname() {
            None => {
                let comment = format!("No nickname for client {:?}", client.clone());
                return Err(BE::new(CustomError {}, &comment));
            }
            Some(n) => n,
        };

        drop(client_repository);
        let msg = match &self.quit_message {
            Some(m) => m.clone(),
            None => nickname,
        };
        let mut sv = server
            .lock()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
        let result = sv.quit_user(client_id as usize, msg)?;
        Ok(vec![result])
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
