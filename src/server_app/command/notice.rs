
use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{CommandResult};
use super::{CommandType, privmsg::PrivMsg};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};

#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub receivers: Vec<String>,
    pub message: String,
}

impl CommandType for Notice {
    fn execute(&self, server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo, client_id: usize) -> Result<Vec<CommandResult>, BiblicalError> {
        PrivMsg{receivers: self.receivers.clone(), message: self.message.clone()}.execute(server, client_repository, channel_repository, client_id)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}