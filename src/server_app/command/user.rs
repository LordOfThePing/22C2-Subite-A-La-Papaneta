use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::client_info::ClientInfo;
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
pub struct User {
    pub prefix: Option<String>,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
}

impl CommandType for User {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado y me llega un mensaje user lo logeo y agrego a client info.
                if connection.con_name.is_none() {
                    return Ok(vec![cr::err_nonickname()]);
                }
                if connection.con_pass.is_none() {
                    return Ok(vec![cr::err_nopassword()]);
                }
                //Creo un nuevo client info.
                let sender_client = connection.sender_client.clone();
                let mut new_client = ClientInfo::new(sender_client);
                new_client.set_password(connection.con_pass.clone());
                new_client.set_nickname(connection.con_name.clone());
                let result = new_client.set_username(
                    self.username.clone(),
                    self.hostname.clone(),
                    self.servername.clone(),
                    self.realname.clone(),
                );
                if result == cr::ok() {
                    let mut clients = client_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                    clients.add_client(new_client);
                    connection.con_type = ConnectionType::User;
                }

                (Ok(vec![result]), 
                bnfgenerator::user_msg(
                    &connection.con_name.clone().unwrap(), 
                    &self.username,
                    &self.hostname,
                    &self.servername, 
                    &self.realname))   
            }
            ConnectionType::Server => {
                //Si me lo manda un server wasu wasol (Por ahora le dejamos eso)
                let client_nickname = self.prefix.clone().unwrap();
                println!("###########################################################");
                println!("New user: {} {} {} {} {}:", client_nickname, self.username, self.hostname, self.servername, self.realname);
                println!("###########################################################");
                
                let mut client_r_lock = client_repository.write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                
                match client_r_lock.get_client_by_nickname(client_nickname.clone()){
                    Ok(_) => {
                        return Ok(vec![cr::err_nickcollision(client_nickname.clone())])},
                    Err(_) => {
                        let new_dummy_client = ClientInfo{
                            filepath: "file/remote-clients.csv".to_string(),
                            username: Some(self.username.clone()),
                            hostname: Some(self.hostname.clone()),
                            adyacent_servername: Some(connection.con_name.clone().unwrap()),
                            servername: Some(self.servername.clone()),
                            realname: Some(self.realname.clone()),
                            nickname: Some(self.prefix.clone().unwrap()),
                            receives_notices: false,
                            receives_wallops: false,
                            password: None,
                            sender_client: None,
                            oper: false,
                            active: true,
                            channels_joined: 0,
                            away_msg: None,
                            quit_msg: None,
                            invisible: false,
                        };
                        
                        client_r_lock.add_client(new_dummy_client);
                        (Ok(vec![cr::ok()]),
                            bnfgenerator::user_msg(
                                &client_nickname, 
                                &self.username,
                                &self.hostname,
                                &self.servername, 
                                &self.realname))
                    }
                }
            }
            ConnectionType::User => {
                //Si un user ya logeado me manda un user le digo que ya se registro
                return Ok(vec![cr::err_alreadyregistred()])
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
        //println!("result: {:?}", result);
        result
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}
