use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub channels: Vec<String>,
}

impl CommandType for Part {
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
            ConnectionType::NotLogged => Ok(vec![cr::err_notlogged()]),
            ConnectionType::Server => {
                //Ni idea por ahora.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut results = vec![];
                for channel in &self.channels {
                    results.push(self.remove_client_from_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        channel.to_string(),
                        connection.con_name.clone().unwrap(),
                    )?);
                }
                Ok(results)
            }
        }
        //No se parsearon canales?
        //cr::err_needmoreparams("PART".to_string())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}

impl Part {
    fn remove_client_from_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        con_name: String,
    ) -> Result<CommandResult, BiblicalError> {

        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = clients.get_client_mut_by_nickname(con_name)?;

        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

        let mut channel_to_delete = None;
        let result;
        match channels.get_channel_mut_by_name(channel_name.clone()) {
            Ok(c) => {
                result = c.part_client(&client);
                if result == cr::ok() {
                    println!("channels joined: {}", client.channels_joined);
                    if client.channels_joined > 0 {
                        client.channels_joined -= 1;
                    }
                }
                if c.is_empty() {
                    channel_to_delete = Some(c.name.clone());
                }
            }
            Err(_) => {
                return Ok(cr::err_nosuchchannel(channel_name));
            }
        }

        drop(channels);
        if let Some(name) = channel_to_delete {
            let mut channels = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
            channels.remove_by_name(name)?;
        }
        Ok(result)
    }
}
