use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo, SharedServerRepo, SharedConnectionRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};



#[derive(Debug, PartialEq, Eq)]
pub struct Topic {
    pub prefix: Option<String>,
    pub channel: String,
    pub topic: Option<String>,
}

impl CommandType for Topic {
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
                //Si no esta logeado que no pueda mandar oper.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Si me llega de un server ?!?
                //todo!();
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let mut results: Vec<CommandResult> = vec![];
                let client = clients.get_client_by_nickname(connection.con_name.clone().unwrap())?;
    
                match client.get_nickname(){
                    Some(c) => {
                        match channels.get_channel_mut_by_name(self.channel.clone()) {
                            Ok(chan) => {
                
                                match self.topic.clone() {
                                    Some(t) => {
                                        results.push(chan.set_topic(Some(t), c));
                                    }, 
                                    None => {
                                        results.push(chan.show_topic());
                                    }
                                }
        
                            }
                            Err(_) => {
                                results.push(cr::err_nosuchchannel(self.channel.clone()));
                            }
                        }
                        
                    },
                    None => {
                        results.push(cr::err_nonickname()); 
                    }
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
