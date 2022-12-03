use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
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
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar whois.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //algo?
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let client_repository = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut userinfo: Vec<String> = Vec::new();
                //Es seguro hacer unwrap
                let sender_nick = connection.con_name.clone().unwrap();
                for matchname in &self.nickmask {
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
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
