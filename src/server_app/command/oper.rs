use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use crate::server_app::utils::bnfgenerator;
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Oper {
    pub prefix: Option<String>,
    pub nickname: String,
    pub password: String,
}

impl CommandType for Oper {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar oper.
                (
                    Ok(vec![cr::err_notlogged()]),
                    bnfgenerator::oper_msg(
                        self.prefix.clone(),
                        self.nickname.clone(),
                        self.password.clone(),
                    ),
                )
            }
            ConnectionType::Server => {
                //Si me llega de un server ?!?
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                //Notese que es seguro hacer el unwrap.
                let client =
                    client_repository.get_client_mut_by_nickname(self.prefix.clone().unwrap())?;

                let result = if let (Some(nick), Some(pass)) =
                    (client.get_nickname(), client.get_password())
                {
                    if pass == self.password && nick == self.nickname {
                        Ok(vec![client.set_operator()])
                    } else {
                        Ok(vec![cr::err_passwdmismatch()])
                    }
                } else {
                    Ok(vec![cr::err_passwdmismatch()])
                };
                (
                    result,
                    bnfgenerator::oper_msg(
                        self.prefix.clone(),
                        self.nickname.clone(),
                        self.password.clone(),
                    ),
                )
            }
            ConnectionType::User => {
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                //Notese que es seguro hacer el unwrap.
                let client = client_repository
                    .get_client_mut_by_nickname(connection.con_name.clone().unwrap())?;

                let result = if let (Some(nick), Some(pass)) =
                    (client.get_nickname(), client.get_password())
                {
                    if pass == self.password && nick == self.nickname {
                        Ok(vec![client.set_operator()])
                    } else {
                        Ok(vec![cr::err_passwdmismatch()])
                    }
                } else {
                    Ok(vec![cr::err_passwdmismatch()])
                };

                (
                    result,
                    bnfgenerator::oper_msg(
                        connection.con_name.clone(),
                        self.nickname.clone(),
                        self.password.clone(),
                    ),
                )
            }
        };
        //Broadcast to other servers
        let server_r_lock = server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap() {
                continue;
            }
            let sender = server
                .sender_client
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;

            sender
                .send(ServerResponse::Message(broadcast_msg.clone()))
                .map_err(|err| -> BE { BE::new(err, "Couldn't send to server via channel") })?;
        }
        result
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
