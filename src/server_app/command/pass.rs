use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    pub password: String,
}

impl CommandType for Pass {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                client.set_password(Some(self.password.clone()));
                vec![cr::ok()]
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}