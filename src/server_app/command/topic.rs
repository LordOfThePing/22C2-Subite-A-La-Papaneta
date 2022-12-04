use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo, SharedServerRepo, SharedConnectionRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::utils::bnfgenerator;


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
        
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar oper.
                return Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                let mut results = vec!();
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = channels.get_channel_mut_by_name(self.channel.clone())?;
                let requester_nickname = self.prefix.as_ref().unwrap().clone();

                if let None = &self.topic {
                    results.push(channel.set_topic(self.topic.clone(), requester_nickname.clone()))
                }
                (Ok(results), bnfgenerator::topic_msg(&requester_nickname, &self.channel, self.topic.clone()))
            }
            ConnectionType::User => {
                
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let clients = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let mut results: Vec<CommandResult> = vec![];
                let client = clients.get_client_by_nickname(connection.con_name.clone().unwrap())?;
    
                match client.get_nickname(){
                    Some(c) => {
                        match channels.get_channel_mut_by_name(self.channel.clone()) {
                            Ok(chan) => {
                
                                match self.topic.clone() {
                                    Some(t) => {
                                        results.push(chan.set_topic(Some(t), c.clone()));
                                    }, 
                                    None => {
                                        results.push(chan.show_topic(c.clone()));
                                    }
                                }
        
                            }
                            Err(_) => {
                                return Ok(vec![cr::err_nosuchchannel(self.channel.clone())]);
                            }
                        }
                        (Ok(results), bnfgenerator::topic_msg(&c, &self.channel, self.topic.clone()))
                    },
                    None => {
                        return Ok(vec![cr::err_nonickname()])
                    }
                }
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;

        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap(){
                continue;
            }
            let sender = server.sender_client.lock()
                .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            sender.send(ServerResponse::Message(broadcast_msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
        }
        result
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
