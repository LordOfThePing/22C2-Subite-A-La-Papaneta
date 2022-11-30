use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::channel::Channel;
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};
use crate::server_app::client_info::ClientInfo;

#[derive(Debug, PartialEq, Eq)]
pub struct Join {
    pub channels: Vec<String>,
    pub keys: Vec<String>,
}

impl CommandType for Join {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut results = vec![];
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let max = clients.get_max_channels_per_user();
        let client = clients.get_client_mut_by_id(client_id)?;

        for i in 0..self.channels.len() {
            if client.channels_joined >= max {
                results.push(cr::err_toomanychannels(self.channels[i].clone()));
                break
            }
            let key = if self.keys.is_empty() || self.keys.len() <= i {
                None
            } else {
                Some(self.keys[i].clone())
            };
            results.extend(self.add_client_to_channel(
                client,
                channel_repository.clone(),
                self.channels[i].clone(),
                key.clone()
            )?);
        }
        Ok(results)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Join {
    fn add_client_to_channel(
        &self,
        client: &mut ClientInfo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        key: Option<String>
    ) -> Result<Vec<CommandResult>, BiblicalError> {

        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        let mut results = vec![];

        match channels.get_channel_mut_by_name(channel_name.clone()) {
            Ok(channel) => {
                let aux = channel.join_client(client, key);
                if aux == cr::ok() {
                    client.channels_joined += 1;
                    results.push(channel.show_topic());
                    results.push(channel.list_nicknames());
                } else {
                    results.push(aux);
                }
            }
            Err(_) => {
                let mut new_channel = Channel::new(channel_name, client, key);
                results.push(new_channel.show_topic());
                results.push(new_channel.list_nicknames());
                channels.add_channel(new_channel);
            }
        }

        Ok(results)
    }
}
