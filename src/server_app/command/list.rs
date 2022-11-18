use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::{server_lib::{SharedChannelRepo, SharedClientRepo, Server}}};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct List {
    pub channels: Option<Vec<String>>,
}


impl CommandType for List {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, _client_id: usize) -> Result<Vec<CommandResult>,BiblicalError> {
        let mut results = vec![cr::rpl_liststart()];      
        let channel_repository = channel_repository.read().map_err(|err|
            -> BE {BE::new(err, "Poisoned Channel Repository")})?;

        for channel in channel_repository.as_iter(){
                results.push(channel.list());
        }
        results.push(cr::rpl_listend());
        Ok(results)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl List {
    fn execute_old(&self, _server: Arc<Mutex<Server>>, _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, _client_id: usize) -> Result<Vec<CommandResult>,BiblicalError> {
            let mut results = vec![cr::rpl_liststart()];
            let channels_to_display = self.select_channel_names(
                channel_repository.clone(),
                self.channels.clone());
            
            for channel in channels_to_display{
                if let Some(result) = self.display_channel(channel_repository.clone(), channel){
                    results.push(result);
                }
            }
            results.push(cr::rpl_listend());
            results
    }

    fn select_channel_names(
        &self, 
        channel_repository: SharedChannelRepo,
        channels: Option<Vec<String>>
    ) -> Result<Vec<String>, BiblicalError>{
        let mut channel_repository = channel_repository.read().map_err(|err|
            -> BE {BE::new(err, "Poisoned Channel Repository")})?;

        match channels{
            Some(l) => Ok(l),
            None => {
                let mut channels_to_display = 
                    Vec::with_capacity(channel_repository.len());
                for ch in channel_repository.as_iter(){
                    channels_to_display.push(ch.name.clone());
                }
                Ok(channels_to_display)
            }
        }
    }

    fn display_channel(
        &self,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        ) -> Result<CommandResult, BiblicalError> {
            let mut channel_repository = channel_repository.write().map_err(|err|
                -> BE {BE::new(err, "Poisoned Channel Repository")})?;
            let channel = channel_repository.get_channel_by_name(channel_name)?;
            Ok(channel.list())
    }
}
