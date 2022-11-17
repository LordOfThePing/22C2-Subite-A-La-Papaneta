use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct NoCMD {
    pub error_code: Option<String>,
}

impl CommandType for NoCMD {
    fn execute(&self, _server: Arc<Mutex<Server>>, _client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, _client_id: usize) -> Vec<CommandResult> {
        vec![cr::err_unknowncommand()]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}