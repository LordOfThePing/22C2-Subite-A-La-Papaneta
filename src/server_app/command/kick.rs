use super::CommandType;

use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use crate::server_app::utils::bnfgenerator;
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Kick {
    pub prefix: Option<String>, 
    pub channel_names: Vec<String>,
    pub nicknames: Vec<String>,
    pub comment: Option<String>,
}

impl CommandType for Kick {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado y me llega un mensaje user lo logeo y agrego a client info.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                //Si me lo manda un server hago el kick command normal 
                (self.execute_kick(
                    server, 
                    connection_repository.clone(), 
                    client_repository, 
                    channel_repository, 
                    server_repository.clone(), 
                    connection_id, 
                    self.prefix.clone()), 
                bnfgenerator::kick_msg(self.prefix.clone(), self.channel_names.clone(), self.nicknames.clone(), self.comment.clone()))
            }
            ConnectionType::User => {
                //Si un user ya logeado me manda un kick, pregunto si es oper primero. 
                
                    (self.execute_kick(
                        server, 
                        connection_repository.clone(), 
                        client_repository.clone(), 
                        channel_repository.clone(), 
                        server_repository.clone(), 
                        connection_id, 
                        connection.con_name.clone()), 
                    bnfgenerator::kick_msg(connection.con_name.clone(), self.channel_names.clone(), self.nicknames.clone(), self.comment.clone()))
            }
        };
        
        //Broadcast to other servers
        let server_r_lock = server_repository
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

impl Kick {
    pub fn execute_kick(
        &self,
        _server: Arc<Mutex<Server>>,
        _connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        _connection_id: usize,
        requestor_name: Option<String>
    ) -> Result<Vec<CommandResult>, BiblicalError> {

        let mut results = vec![];
        let mut channels = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        let clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        if self.channel_names.len() != self.nicknames.len() {
            results.push(cr::err_badchanmask()); 
        } else if let Some(name) = requestor_name.clone(){
            for (ch, ni) in self.channel_names.iter().zip(self.nicknames.iter()){
                match channels.get_channel_mut_by_name((*ch).clone()) {
                    Ok(chan) => {
                        let client = clients.get_client_by_nickname((*ni).clone())?; 
                        let cr = chan.kick_user(
                            client, 
                            name.clone(),
                            self.comment.clone()
                        );
                        results.push(cr); 
                        
                        if let Some(sender) = &client.sender_client{
                            let com = match self.comment.clone() {
                                Some(c) => format!("Kicked from: <{}> Message: {c}\n", chan.name), 
                                None => format!("Kicked from: <{}> Message: <none>\n", chan.name),
                            };
                            sender
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                            .send(ServerResponse::Message(com))
                            .map_err(|err| -> BE { BE::new(err, "") })?;
                        }

                    }
                    Err(_) => {
                        results.push(cr::err_nosuchchannel((*ch).clone()));
                    }
                }
                
            }
        
        } else {
            results.push(cr::err_nonickname()); 

        }

        Ok(results)
    }    
}