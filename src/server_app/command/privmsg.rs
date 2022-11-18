use std::{sync::{Mutex, Arc}, any::Any, io::Error};
use crate::{server_app::{server_lib::{SharedChannelRepo, SharedClientRepo, Server}, client_handler::ServerResponse}};
use crate::server_app::{channel, client_info::ClientInfo};
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct PrivMsg {
    pub receivers: Vec<String>,
    pub message: String,
}


impl CommandType for PrivMsg {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, client_id: usize) -> Result<Vec<CommandResult>, BiblicalError> {
        let nickname = match client_repository
        .read()
        .map_err(|err| -> BE {BE::new(err, "Poisoned Client Repository")})?
        .get_client_by_id(client_id)?
        .get_nickname() {
            None => {
                let comment = format!("No nickname for client").as_str();
                return Err(BE::new(CustomError{}, comment))
            },
            Some(nick) => nick.clone(),
        };
        let mut results = vec![];
        for receiver in &self.receivers{
            if channel::is_channel(receiver.clone()){
                let result = self.handle_message_to_channel(
                    client_repository.clone(),
                    channel_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    nickname.clone())?;
                results.push(result);
            } else {
                let result = self.handle_message_to_client(
                    client_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    nickname.clone(),
                    None
                )?;
                results.push(result);
            }
        }

        Ok(results)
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
        ) -> Result<CommandResult, BiblicalError> {
            let channels = channel_repository.read().map_err(|err| -> BE {BE::new(err, "Poisoned Channel Repository")})?;

            match channels.as_iter().find(|ch| ch.name == channel_name) {
                None => Ok(cr::err_nosuchnick(channel_name.clone())),
                Some(channel) => {
                    if !channel.user_in_channel(sender_nick.clone()){
                        return Ok(cr::err_cannotsendtochan(channel_name.clone()))
                    }
                    for user in &channel.clients {
                        let nickname = match user.get_nickname() {
                            None => {
                                let comment = format!("No nickname for client {:?}", user.clone()).as_str();
                                return Err(BE::new(CustomError{}, comment))
                            },
                            Some(nick) => nick.clone()
                        };
                        if nickname != sender_nick {
                            self.handle_message_to_client(
                                client_repository.clone(),
                                nickname.clone(),
                                message.clone(),
                                sender_nick.clone(),
                                Some(channel_name.clone()))?;
                        }
                    }
                    Ok(cr::ok())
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
        ) -> Result<CommandResult, BiblicalError> {
        
            let clients = client_repository.read().map_err(|err| -> BE {BE::new(err, "Poisoned Client Repository")})?;

            match clients.get_client_by_nickname(addressee_nick.clone()){
                Err(_) => return Ok(cr::err_nosuchnick(addressee_nick)),
                Ok(client) => {
                    if client.active{
                        self.send_message_to_client(
                            client,
                            message,
                            sender_nick,
                            channel_name
                        )?;
                        Ok(cr::ok())
                    } else {
                        Ok(cr::err_nosuchnick(addressee_nick))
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
    ) -> Result<(), BiblicalError>{
        let text = match channel_name{
            None => format!("{sender_nick}: {msg}\n"),
            Some(ch) => format!("{sender_nick} (via {}): {msg}\n", ch),
        };

        client.sender_client.lock().map_err(|err| -> BE {BE::new(err, "Poisoned Sender Client")})?.send(ServerResponse::Message(text)).
            map_err(|err| -> BE {BE::new(err, "")})?;
        Ok(())
    }
}