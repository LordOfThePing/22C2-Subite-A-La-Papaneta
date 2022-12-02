use std::{sync::{Arc, Mutex}, any::Any};

use crate::{server_app::{server_lib::{Server, SharedClientRepo, SharedChannelRepo, SharedConnectionRepo, SharedServerRepo}, biblical_error::{BiblicalError, BiblicalError as BE}, connection_info::ConnectionType}, command_result::CommandResult};
use crate::command_result as cr;
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct ChannelMode {
    pub prefix: Option<String>,
    pub channel_name: String,
    pub operation: String,
    pub flag: String,
    pub arg: String,
}

pub struct UserMode {
    pub prefix: Option<String>,
    pub nickname: String,
    pub operation: String,
    pub flag: String,
    pub arg: String,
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
                //todo!();
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut channel_repository = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
            
                match channel_repository.get_channel_mut_by_name(self.channel_name.clone()){
                    Err(_) => Ok(vec![cr::err_nosuchchannel(self.channel_name.clone())]),
                    Ok(channel) => {
                        if channel.is_oper(connection.con_name.clone().unwrap()){
                            channel.update_mode(self.operation.clone(), 
                                self.flag.clone(),
                                self.arg.clone());
                            Ok(vec![cr::ok()])
                        } else {
                            Ok(vec![cr::err_chanoprivsneeded(channel.name.clone())])
                        }
                    }
                }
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
                //todo!();
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                
                let mut client_repository = client_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                
                let sender = client_repository.get_client_by_nickname(connection.con_name.clone().unwrap())?;
                if sender.is_operator(){
                    match client_repository.get_client_mut_by_nickname(self.nickname.clone()){
                        Err(_) => {return Ok(vec![cr::err_nosuchnick(self.nickname.clone())])},
                        Ok(client) => {
                            client.update_mode(self.operation.clone(), 
                                self.flag.clone(),
                                self.arg.clone());
                            }
                        }
                }
                Ok(vec![cr::ok()])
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
