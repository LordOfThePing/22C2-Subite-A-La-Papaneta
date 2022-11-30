use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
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
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut results = vec![cr::rpl_liststart()];
        let channel_repository = channel_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        let client_repository = client_repository.read().map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = client_repository.get_client_by_id(client_id)?;
        let client_nickname = match client.get_nickname() {
            None => {
                let comment = format!("No nickname for client {:?}", client.clone());
                return Err(BE::new(CustomError {}, &comment));
            }
            Some(n) => n,
        };

        for channel in channel_repository.as_iter() {
            if let Some(result) = channel.list(client_nickname.clone()){
                results.push(result);
            }
        }
        results.push(cr::rpl_listend());
        Ok(results)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}