use std::{sync::{Arc, Mutex}, any::Any};

use crate::{server_app::{server_lib::{Server, SharedClientRepo, SharedChannelRepo}, biblical_error::{BiblicalError, BiblicalError as BE}}, command_result::CommandResult};
use crate::command_result as cr;
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct ChannelMode {
    pub channel_name: String,
    pub operation: String,
    pub flag: String,
    pub arg: String,
}

pub struct UserMode {
    pub nickname: String,
    pub operation: String,
    pub flag: String,
    pub arg: String,
}

impl CommandType for ChannelMode {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut channel_repository = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        
        match channel_repository.get_channel_mut_by_name(self.channel_name.clone()){
            Err(_) => Ok(vec![cr::err_nosuchchannel(self.channel_name.clone())]),
            Ok(channel) => {
                channel.update_mode(self.operation.clone(), 
                    self.flag.clone(),
                    self.arg.clone());
                Ok(vec![cr::ok()])
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandType for UserMode {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut client_repository = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        
        match client_repository.get_client_mut_by_nickname(self.nickname.clone()){
            Err(_) => Ok(vec![cr::err_nosuchnick(self.nickname.clone())]),
            Ok(client) => {
                client.update_mode(self.operation.clone(), 
                    self.flag.clone(),
                    self.arg.clone());
                Ok(vec![cr::ok()])
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
