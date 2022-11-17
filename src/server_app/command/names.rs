use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    pub channels: Option<Vec<String>>,
}


impl CommandType for Names {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, _client_id: usize) -> Vec<CommandResult> {
        let mut results = vec![];
        let display_channelless_users = self.channels.is_none();
        let channels_to_display = self.select_channel_names(
            channel_repository.clone(),
            self.channels.clone());

        for channel in channels_to_display {
            if let Some (result) = self.list_nicknames_channel(
                channel_repository.clone(), channel.clone()){
                results.push(result);
            }
            results.push(cr::rpl_endofnames(channel))
        }

        if display_channelless_users{
            results.extend(self.list_channelless_nicknames(client_repository.clone(), channel_repository.clone()))
        }

        results
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Names {
    fn select_channel_names(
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
    }

    fn list_channelless_nicknames(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo
    ) -> Vec<CommandResult>{

        let mut channellesnicknames = vec![];
        for client in client_repository.read().unwrap().as_iter() {
            if !client.is_valid() {
                continue;
            }
            let nickname = client.get_nickname().unwrap();
            let mut is_channelless = true;
            for channel in channel_repository.read().unwrap().as_iter() {
                if channel.user_in_channel(nickname.clone()) {
                    is_channelless = false;
                }
            }
            if is_channelless {
                channellesnicknames.push(nickname.clone())
            }
        }
        vec![
            cr::rpl_namreply("*".to_string(), channellesnicknames),
            cr::rpl_endofnames("*".to_string()),
        ]
    }

    fn list_nicknames_channel(
        &self,
        channel_repository: SharedChannelRepo,
        channel_name: String
    ) -> Option<CommandResult> {
        match channel_repository.read().unwrap().get_channel_by_name(channel_name){
            None => None,
            Some(channel) => Some(channel.list_nicknames())
        }
    }
}
