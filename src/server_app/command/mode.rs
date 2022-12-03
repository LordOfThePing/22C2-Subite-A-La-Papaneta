use std::{sync::{Arc, Mutex}, any::Any};

use crate::{server_app::{server_lib::{Server, SharedClientRepo, SharedChannelRepo, SharedConnectionRepo, SharedServerRepo}, biblical_error::{BiblicalError, BiblicalError as BE}, connection_info::ConnectionType}, command_result::CommandResult};
use crate::command_result as cr;
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct ChannelMode {
    pub channel_name: String,
    pub operation: Option<char>,
    pub flags: Option<char>,
    pub arg: Option<String>,
}

pub struct UserMode {
    pub nickname: String,
    pub operation: Option<char>,
    pub flags: Option<char>,
    pub arg: Option<String>,
}

impl CommandType for ChannelMode {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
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
                //Si no esta logeado que no pueda mandar oper.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Si me llega de un server ?!?
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut channel_repository = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

                match channel_repository.get_channel_mut_by_name(self.channel_name.clone()){
                    Err(_) => Ok(vec![cr::err_nosuchchannel(self.channel_name.clone())]),
                    Ok(channel) => {
                        match (self.flags, self.operation) {
                            (Some(fl), Some(op)) => 
                                Ok(channel.update_mode(op,fl,self.arg.clone(), connection.con_name.clone().unwrap())), 
                            (None, None) => Ok(channel.list_modes()), 
                            (_, _) => Ok(vec![cr::err_needmoreparams("MODE".to_string())])
                        }
                    }
                }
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
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
        .read()
        .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar oper.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Si me llega de un server ?!?
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                
                let mut client_repository = client_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                
                let sender = client_repository.get_client_by_nickname(connection.con_name.clone().unwrap())?;
                if sender.is_operator(){
                    match client_repository.get_client_mut_by_nickname(self.nickname.clone()){
                        Err(_) => {
                            return Ok(vec![cr::err_nosuchnick(self.nickname.clone())]);
                        }
                        Ok(client) => {
                            return match (self.flags, self.operation) {
                                (Some(fl), Some(op)) => 
                                    Ok(vec![
                                        client.update_mode(
                                            op, 
                                            fl,
                                            self.arg.clone()
                                        )
                                    ]),
                                (None, None) => Ok(vec![client.list_modes()]), 
                                (_, _) => Ok(vec![cr::err_needmoreparams("MODE".to_string())])
                            }; 
                        }
                    }
                } else {
                    return Ok(vec![cr::err_noprivileges()]); 
                }
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
