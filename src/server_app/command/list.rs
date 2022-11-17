use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct List {
    pub channels: Option<Vec<String>>,
}


impl CommandType for List {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, _client_id: usize) -> Vec<CommandResult> {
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

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl List {
    fn select_channel_names(
        &self, 
        channel_repository: SharedChannelRepo,
        channels: Option<Vec<String>>
    ) -> Vec<String>{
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
    }

    fn display_channel(
        &self,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        ) -> Option<CommandResult> {
            match channel_repository.read().unwrap().get_channel_by_name(channel_name){
                None => None,
                Some(c) => Some(c.list())
            }
        }
}
