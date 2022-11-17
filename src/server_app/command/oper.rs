
use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Oper {
    pub username: String,
    pub password: String,
}

impl CommandType for Oper {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        match client_repository.write().unwrap().get_client_mut_by_id(client_id){
            None => vec![cr::err_noclient()],
            Some(client) => {
                if client.get_nickname().is_none(){
                    return vec![cr::err_nonickname()];
                }
                if client.get_password().is_none(){
                    return vec![cr::err_nopassword()];
                }
                if client.get_password().unwrap() != self.password
                    || client.get_username().unwrap() != self.username {
                    return vec![cr::err_passwdmismatch()];
                }
                client.set_operator();
                vec![cr::ok()]   
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
