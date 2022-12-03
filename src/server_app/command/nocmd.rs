use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::BiblicalError;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct NoCMD {
    pub error_code: Option<String>,
}

impl CommandType for NoCMD {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        _connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        _client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        Ok(vec![cr::err_unknowncommand()])
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
