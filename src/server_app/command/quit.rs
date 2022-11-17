use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    pub quit_message: Option<String>,
}

impl CommandType for Quit {
    fn execute(&self, server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        let client_repository = client_repository.read().unwrap();
        let client = client_repository.get_client_by_id(client_id);
        let nickname = match client {
            None => "".to_string(),
            Some(c) => {
                match c.get_nickname(){
                    None => "".to_string(),
                    Some(n) => n,
                }
            }
        };

        drop(client_repository);
        let msg = match &self.quit_message {
            Some(m) => m.clone(),
            None => nickname,
        };
        let mut sv = server.lock().unwrap();
        vec![sv.quit_user(client_id as usize, msg)]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}