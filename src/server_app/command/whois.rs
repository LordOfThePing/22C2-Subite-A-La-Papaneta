use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct WhoIs {
    pub nickmask: Vec<String>,
    pub server: Option<String>,
}

impl CommandType for WhoIs {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let client_repository = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        let mut userinfo: Vec<String> = Vec::new();

        for matchname in &self.nickmask {
            let sender = client_repository.get_client_by_id(client_id)?;

            let sender_nick = match sender.get_nickname() {
                None => {
                    let comment = format!("No nickname for client {:?}", sender.clone());
                    return Err(BE::new(CustomError {}, &comment));
                }

                Some(nickname) => nickname,
            };

            for client in client_repository.as_iter() {
                let cur_nickname = match client.get_nickname() {
                    Some(nick) => nick,
                    None => {
                        continue;
                    }
                };

                if !client.is_valid() || sender_nick == cur_nickname || !client.has_info() {
                    continue;
                }
                let uinfo = client.get_username_info().clone();
                if cur_nickname.contains(matchname) && !userinfo.contains(&uinfo) {
                    userinfo.push(uinfo);
                }
            }
        }

        let mut vec = vec![];
        if userinfo.is_empty() {
            vec.push(cr::rpl_whoisreply("No matches found".to_string()));
        }
        for uinfo in userinfo {
            vec.push(cr::rpl_whoisreply(uinfo))
        }
        vec.push(cr::rpl_endofwhois());
        Ok(vec)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
