use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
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
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar names.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Ni idea.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut results = vec![];
                let display_channelless_users = self.channels.is_none();
                let channel_repository_lock = channel_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

                for channel in channel_repository_lock.as_iter() {
                    results.push(channel.list_nicknames());
                    results.push(cr::rpl_endofnames(channel.name.clone()));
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

    fn server_expects_response(&self) -> bool {
        false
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
