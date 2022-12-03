use super::{privmsg::PrivMsg, CommandType};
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
pub struct Notice {
    pub receivers: Vec<String>,
    pub message: String,
}

impl CommandType for Notice {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let result = PrivMsg {
            prefix: None, 
            receivers: self.receivers.clone(),
            message: self.message.clone(),
        }
        .execute(
            server,
            connection_repository,
            client_repository,
            channel_repository,
            server_repository,
            client_id,
        );
        if let Ok(res) = result {
            //Capaz agregar cr::ok() cuando saca rpl_away
            let r: Vec<CommandResult> = res
                .into_iter()
                .filter(|r| r.code != cr::rpl_away(String::from(""), String::from("")).code)
                .collect();
            Ok(r)
        } else {
            result
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
