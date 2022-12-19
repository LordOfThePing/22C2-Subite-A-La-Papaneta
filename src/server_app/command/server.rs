use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::command::CommandType;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_info::ServerInfo;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::any::Any;
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq, Eq)]
pub struct ServerMSG {
    pub prefix: Option<String>,
    pub servername: String,
}

impl CommandType for ServerMSG {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let mut connection = connections.get_connection_mut_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                if connection.con_pass.is_none() {
                    return Ok(vec![cr::err_nopassword()]);
                }
                connection.set_con_name(self.servername.clone());

                let sender_client = connection.sender_client.clone();
                let new_server = ServerInfo::new(
                    sender_client.clone(),
                    self.servername.clone(),
                    self.servername.clone(),
                    connection.con_pass.clone().unwrap(),
                );

                match new_server {
                    None => Ok(vec![cr::err_passwdmismatch()]),
                    Some(new_sv) => {
                        let mut server_repository_lock = server_repository
                            .write()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                        server_repository_lock.add_server(new_sv);
                        connection.con_type = ConnectionType::Server;

                        let sender_lock = sender_client
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Couldn't lock sender") })?;

                        sender_lock
                            .send(ServerResponse::Message(cr::ok().to_string()))
                            .map_err(|err| -> BE {
                                BE::new(err, "Couldn't send message through sender")
                            })?;

                        let server_lock = server
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Couldn't lock server") })?;

                        for record in server_lock
                            .get_all_records()
                            .into_iter()
                            .map(ServerResponse::Message)
                        {
                            sender_lock.send(record).map_err(|err| -> BE {
                                BE::new(err, "Couldn't send message through sender")
                            })?;
                        }

                        Ok(vec![])
                    }
                }
            }
            ConnectionType::Server => {
                //Si el mensaje server viene de un server se pq nos quiere avisar que se le conecto un server nuevo.
                println!("IS SERVER");
                Ok(vec![cr::err_alreadyregistred()])
            }
            ConnectionType::User => {
                //No puede
                println!("IS USER");
                Ok(vec![cr::err_alreadyregistred()])
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        true
    }
}
