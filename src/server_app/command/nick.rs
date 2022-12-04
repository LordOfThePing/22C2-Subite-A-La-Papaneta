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
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::client_info::ClientInfo;
use crate::server_app::utils::bnfgenerator;

#[derive(Debug, PartialEq, Eq)]
pub struct Nick {
    pub prefix: Option<String>,
    pub nickname: String,
    pub hopcount: Option<u8>,
}

impl CommandType for Nick {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado
                let mut result = vec![];
                match connection.con_pass {
                    None => {
                        result.push(cr::err_nopassword());
                    }
                    Some(_) => {
                        connection.set_con_name(self.nickname.clone());
                        result.push(cr::ok());
                    }
                }
                return Ok(result);
            }
            ConnectionType::Server => {
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client = clients.get_client_mut_by_nickname(self.prefix.clone().unwrap()).unwrap();
                client.set_nickname(Some(self.nickname.clone()));
                let mut channels = channel_repository.write().map_err(|err| -> BE{BE::new(err, "Poisoned Channel Repository")})?;

                for channel in channels.as_iter_mut(){
                    channel.update_client_name(self.prefix.clone().unwrap(), self.nickname.clone());
                }

                (Ok(vec![cr::ok()]), bnfgenerator::nick_msg(&self.prefix.clone().unwrap(), &self.nickname))
            }
            ConnectionType::User => {
                //Ya esta logeado el usuario, quiere cambiar el nick.
                //Buscar si ya existe, si no existe guardar en login.csv y mandar
                let old_nickname = connection.con_name.clone().unwrap();
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                match clients.get_client_by_nickname(self.nickname.clone()){
                    Ok(_) => {
                        return Ok(vec![cr::err_nicknameinuse(self.nickname.clone())]);
                    }
                    Err(_) => {
                        let client = clients.get_client_mut_by_nickname(connection.con_name.clone().unwrap()).unwrap();
                        let result = client.change_nickname(self.nickname.clone());
                        if result.to_string() == cr::ok().to_string(){
                            connection.set_con_name(self.nickname.clone());
                        }else{
                            return Ok(vec![result])
                        }
                    }
                }
                let mut channels = channel_repository.write().map_err(|err| -> BE{BE::new(err, "Poisoned Channel Repository")})?;

                for channel in channels.as_iter_mut(){
                    channel.update_client_name(old_nickname.clone(), self.nickname.clone());
                }
                (Ok(vec![cr::ok()]), bnfgenerator::nick_msg(&old_nickname, &self.nickname))
            }
        };


        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;

        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap(){
                continue;
            }
            let sender = server.sender_client.lock()
                .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            sender.send(ServerResponse::Message(broadcast_msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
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
