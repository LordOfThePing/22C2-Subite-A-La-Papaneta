use std::{sync::{Mutex, Arc}, any::Any, io::Error};
use crate::{server_app::{server_lib::{SharedChannelRepo, SharedClientRepo, Server}, client_handler::ServerResponse}};
use crate::server_app::{channel, client_info::ClientInfo};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct PrivMsg {
    pub receivers: Vec<String>,
    pub message: String,
}


impl CommandType for PrivMsg {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        let nickname = client_repository
        .read()
        .unwrap()
        .get_client_by_id(client_id)
        .unwrap()
        .get_nickname()
        .unwrap()
        .clone();
        let mut results = vec![];
        for receiver in &self.receivers{
            if channel::is_channel(receiver.clone()){
                results.push(self.handle_message_to_channel(
                    client_repository.clone(),
                    channel_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    nickname.clone()));
            } else {
                results.push(self.handle_message_to_client(
                    client_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    nickname.clone(),
                    None,
                ));
            }
        }

        vec![cr::ok()]
    }



    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl PrivMsg {
    fn handle_message_to_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        message: String,
        sender_nick: String,
        ) -> CommandResult {
            let channels = channel_repository.read().unwrap();

            match channels.as_iter().find(|ch| ch.name == channel_name) {
                None => cr::err_nosuchnick(channel_name.clone()),
                Some(channel) => {
                    if !channel.user_in_channel(sender_nick.clone()){
                        return cr::err_cannotsendtochan(channel_name.clone())
                    }
                    for user in &channel.clients {
                        if user.get_nickname().unwrap() != sender_nick {
                            self.handle_message_to_client(
                                client_repository.clone(),
                                user.get_nickname().unwrap().clone(),
                                message.clone(),
                                sender_nick.clone(),
                                Some(channel_name.clone()));
                        }
                    }
                    cr::ok()
                }
            }
    }           
    
    fn handle_message_to_client(
        &self,
        client_repository: SharedClientRepo,
        addressee_nick: String,
        message: String,
        sender_nick: String,
        channel_name: Option<String>
        ) -> CommandResult {
        
            let clients = client_repository.read().unwrap();

            match clients.get_client_by_nickname(addressee_nick.clone()){
                None => cr::err_nosuchnick(addressee_nick),
                Some(client) => {
                    if client.active{
                        match self.send_message_to_client(
                            client,
                            message,
                            sender_nick,
                            channel_name
                        ) {
                            Ok(_) => cr::ok(),
                            Err(_) => cr::err_nonickname(),
                        }
                    } else {
                        cr::err_nosuchnick(addressee_nick)
                    }
                }
            }
    }      
    
    fn send_message_to_client(
        &self,
        client: &ClientInfo,
        msg: String,
        sender_nick: String,
        channel_name: Option<String>
    ) -> Result<(), Error>{
        let text = match channel_name{
            None => format!("{sender_nick}: {msg}\n"),
            Some(ch) => format!("{sender_nick} (via {}): {msg}\n", ch),
        };

        client.sender_client.lock().unwrap().send(ServerResponse::Message(text)).unwrap();
        Ok(())
    }
}