use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::channel::Channel;
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::command::user;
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
pub struct Join {
    pub prefix: Option<String>,
    pub channels: Vec<String>,
    pub keys: Vec<String>,
}

impl CommandType for Join {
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
                //Si no esta logeado que no pueda mandar join.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //Join one at the time
                let mut results = vec![];
                let user_nickname: String = self.prefix.clone().unwrap();

                println!("###########################################################");
                println!("{} has joined {:?}", user_nickname, self.channels);
                println!("###########################################################");

                for i in 0..self.channels.len() {
                    let key = if self.keys.is_empty() || self.keys.len() <= i {
                        None
                    } else {
                        Some(self.keys[i].clone())
                    };
                    results.extend(self.add_client_to_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        self.channels[i].clone(),
                        key.clone(),
                        user_nickname,
                    )?);
                }

                let channel_names_str: Vec<&str> = self.channels.into_iter().map(|name: String| name.as_str()).collect();
                let keys_str: Vec<&str> = self.keys.into_iter().map(|key: String| key.as_str()).collect();

                (Ok(results),
                    bnfgenerator::join_msg("a ", channel_names_str, keys_str)
                )
            }
            ConnectionType::User => {
                let mut results = vec![];

                for i in 0..self.channels.len() {
                    let key = if self.keys.is_empty() || self.keys.len() <= i {
                        None
                    } else {
                        Some(self.keys[i].clone())
                    };
                    results.extend(self.add_client_to_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        self.channels[i].clone(),
                        key.clone(),
                        connection.con_name.clone().unwrap(),
                    )?);
                }

                let user_nickname = connection.con_name.unwrap();
                let channel_names_str: Vec<&str> = self.channels.into_iter().map(|name: String| name.as_str()).collect();
                let keys_str: Vec<&str> = self.keys.into_iter().map(|key: String| key.as_str()).collect();
                
                (Ok(results),
                    bnfgenerator::join_msg(&user_nickname, channel_names_str, keys_str))
                
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
        .read()
        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
    
        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.unwrap(){
                continue;
            }
            let sender = server.sender_client.lock()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            sender.send(ServerResponse::Message(broadcast_msg)).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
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

impl Join {
    fn add_client_to_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        key: Option<String>,
        con_nick: String,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let clients = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        
        let channel_limit = clients.get_max_channels_per_user().clone();
        
        drop(clients);
        
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = clients.get_client_mut_by_nickname(con_nick)?;
        
        if client.channels_joined >= channel_limit {
            return Ok(vec![cr::err_toomanychannels(channel_name)])
        }


        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        let mut results = vec![];
        match channels.get_channel_mut_by_name(channel_name.clone()) {
            Ok(channel) => {
                let aux = channel.join_client(client, key);
                if aux == cr::ok() {
                    client.channels_joined += 1;
                    results.push(channel.show_topic());
                    results.push(channel.list_nicknames());
                } else {
                    results.push(aux);
                }
            }
            Err(_) => {
                let mut new_channel = Channel::new(channel_name, client, key);
                results.push(new_channel.show_topic());
                results.push(new_channel.list_nicknames());
                channels.add_channel(new_channel);
                client.channels_joined += 1;
            }
        }

        Ok(results)
    }
}
