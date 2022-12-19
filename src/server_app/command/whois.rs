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
        channel_repository: SharedChannelRepo,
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
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let channel_repository = channel_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut matched: Vec<String> = Vec::new();
                //Es seguro hacer unwrap
                let sender_nick = connection.con_name.clone().unwrap();
                let mut vec = vec![];
                for matchname in &self.nickmask {
                    for client in client_repository.as_iter_mut() {
                        let cur_nickname = match client.get_nickname() {
                            Some(nick) => nick,
                            None => {
                                continue;
                            }
                        };
                        let server_matched = match (self.server.clone(), client.get_servername()) {
                            (Some(a), Some(b)) => a == b,
                            (Some(_), None) => false,
                            (None, _) => true,
                        };
                        if !client.is_valid()
                            || sender_nick == cur_nickname
                            || !client.has_info()
                            || client.is_invisible()
                        {
                            continue;
                        }
                        // let uinfo = client.get_username_info().clone();
                        if cur_nickname
                            .to_lowercase()
                            .contains(&matchname.to_lowercase())
                            && !matched.contains(&cur_nickname)
                            && server_matched
                        {
                            matched.push(cur_nickname.clone());
                            vec.append(&mut (client.whois()));
                            for ch in channel_repository.as_iter() {
                                if ch.user_in_channel(cur_nickname.clone()) {
                                    vec.push(cr::rpl_whoischannels(
                                        cur_nickname.clone(),
                                        ch.name.clone(),
                                    ))
                                }
                            }
                        }
                    }
                }

                if matched.is_empty() {
                    vec.push(cr::err_nosuchnick(self.nickmask.join(" ")));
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
