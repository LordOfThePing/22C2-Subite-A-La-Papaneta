use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Who {
    pub query: Option<String>,
    pub oper: bool,
}

impl CommandType for Who {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut nicknames: Vec<String> = vec![];

        let client_repository = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        let sender = client_repository.get_client_by_id(client_id)?;

        let sender_nick = match sender.get_nickname() {
            None => {
                let comment = format!("No nickname for client {:?}", sender.clone());
                return Err(BE::new(CustomError {}, &comment));
            }

            Some(nickname) => nickname,
        };

        match &self.query {
            Some(query) => {
                let filter = !(query == "*" || query == "0");
                for mut client in client_repository.as_iter() {
                    let cur_nickname = match client.get_nickname() {
                        None => {
                            continue;
                        }
                        Some(cur_nickname) => cur_nickname,
                    };
                    if !client.is_valid() || sender_nick == cur_nickname {
                        continue;
                    }
                    let oper_filter = client.is_operator() || !self.oper;
                    if (cur_nickname.contains(query) || !filter) && oper_filter {
                        nicknames.push(cur_nickname);
                    }
                }
            }

            None => {
                for client in client_repository.as_iter() {
                    match client.get_nickname() {
                        None => {
                            continue;
                        }
                        Some(cur_nickname) => {
                            if !client.is_valid() || sender_nick == cur_nickname {
                                continue;
                            }
                            nicknames.push(cur_nickname);
                        }
                    }
                }
            }
        }

        let mut vec = vec![];
        for nickname in nicknames {
            vec.push(cr::rpl_whoreply(nickname))
        }
        vec.push(cr::rpl_endofwho());
        Ok(vec)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
