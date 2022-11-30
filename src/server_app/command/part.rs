use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub channels: Vec<String>,
}

impl CommandType for Part {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut results = vec![];
        for channel in &self.channels {
            results.push(self.remove_client_from_channel(
                client_repository.clone(),
                channel_repository.clone(),
                channel.to_string(),
                client_id,
            )?);
        }
        Ok(results)
        //No se parsearon canales?
        //cr::err_needmoreparams("PART".to_string())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Part {
    fn remove_client_from_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        client_id: usize,
    ) -> Result<CommandResult, BiblicalError> {
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = clients.get_client_mut_by_id(client_id)?;

        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

        let mut channel_to_delete = None;
        let result;
        match channels.get_channel_mut_by_name(channel_name.clone()) {
            Ok(c) => {
                result = c.part_client(&client);
                if result == cr::ok() {
                    client.channels_joined -= 1;
                }
                if c.is_empty() {
                    channel_to_delete = Some(c.name.clone());
                }
            }
            Err(_) => {
                return Ok(cr::err_nosuchchannel(channel_name));
            }
        }

        drop(channels);
        if let Some(name) = channel_to_delete {
            let mut channels = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
            channels.remove_by_name(name)?;
        }
        Ok(result)
    }
}
