use super::{privmsg::PrivMsg, CommandType};
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::BiblicalError;
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub receivers: Vec<String>,
    pub message: String,
}

impl CommandType for Notice {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let result = PrivMsg {
            receivers: self.receivers.clone(),
            message: self.message.clone(),
        }
        .execute(server, client_repository, channel_repository, client_id);
        return if result.is_ok() {
            //Capaz agregar cr::ok() cuando saca rpl_away
            let r: Vec<CommandResult> = result.unwrap().into_iter().filter(|r| r.code != cr::rpl_away(String::from(""),String::from("")).code)
                .collect();
            Ok(r)
        } else {
            result
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
