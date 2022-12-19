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
pub struct Who {
    pub query: Option<String>,
    pub oper: bool,
}

impl CommandType for Who {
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
                //Si no esta logeado que no pueda mandar who.
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                //algo i guess
                Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::User => {
                let mut nicknames: Vec<String> = vec![];

                let client_repository = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                //Es seguro hacer este unwrap
                let sender_nick = connection.con_name.clone().unwrap();

                match &self.query {
                    Some(query) => {
                        let no_filter = query == "*" || query == "0";
                        for client in client_repository.as_iter() {
                            let cur_nickname = match client.get_nickname() {
                                None => {
                                    continue;
                                }
                                Some(cur_nickname) => cur_nickname,
                            };

                            if !client.is_valid()
                                || sender_nick == cur_nickname
                                || client.is_invisible()
                            {
                                continue;
                            }

                            // busca solo operadores
                            let oper_filter = client.is_operator() || !self.oper;

                            if (cur_nickname.contains(query) || no_filter) && oper_filter {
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
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
