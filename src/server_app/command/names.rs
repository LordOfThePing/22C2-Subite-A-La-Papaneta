use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    pub channels: Option<Vec<String>>,
}

impl CommandType for Names {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut results = vec![];
        let display_channelless_users = self.channels.is_none();

        let client_repository_lock = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        
        let client = client_repository_lock.get_client_by_id(client_id)?;
        match client.get_nickname(){
            None => Ok(vec![cr::err_nonickname()]),
            Some(nickname) => {
                let channel_repository_lock = channel_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
    
                for channel in channel_repository_lock.as_iter() {
                    if channel.visible_to(nickname.clone()){
                        results.push(channel.list_nicknames());
                        results.push(cr::rpl_endofnames(channel.name.clone()));
                    }
                }
        
                if display_channelless_users {
                    let channelless_users_result = self.list_channelless_nicknames(
                        client_repository.clone(),
                        channel_repository.clone(),
                    )?;
                    results.extend(channelless_users_result);
                }
                Ok(results)
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Names {
    /*fn select_channel_names(
        &self,
        channel_repository: SharedChannelRepo,
        channels: Option<Vec<String>>) -> Vec<String>{
        match channels{
            Some(l) => l,
            None => {
                let mut channels_to_display =
                    Vec::with_capacity(channel_repository.read().unwrap().len());
                for ch in channel_repository.read().unwrap().as_iter(){
                    channels_to_display.push(ch.name.clone());
                }
                channels_to_display
            }
        }
    }*/

    fn list_channelless_nicknames(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut channellesnicknames = vec![];
        for client in client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?
            .as_iter()
        {
            if !client.is_valid() {
                continue;
            }
            let nickname = match client.get_nickname() {
                None => {
                    let comment = format!("No nickname for client {:?}", client);
                    return Err(BE::new(CustomError {}, &comment));
                }

                Some(nickname) => nickname,
            };
            let mut is_channelless = true;
            for channel in channel_repository
                .read()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?
                .as_iter()
            {
                if channel.user_in_channel(nickname.clone()) {
                    is_channelless = false;
                }
            }
            if is_channelless {
                channellesnicknames.push(nickname.clone())
            }
        }
        Ok(vec![
            cr::rpl_namreply("*".to_string(), channellesnicknames),
            cr::rpl_endofnames("*".to_string()),
        ])
    }
    /*
    fn list_nicknames_channel(
        &self,
        channel_repository: SharedChannelRepo,
        channel_name: String
    ) -> Result<Option<CommandResult>, BiblicalError> {
        match channel_repository.read().map_err(|err| -> BE {BE::new(err, "Poisoned Channel Repository")}).get_channel_by_name(channel_name){
            None => Ok(None),
            Some(channel) => Ok(Some(channel.list_nicknames()))
        }
    }*/
}
