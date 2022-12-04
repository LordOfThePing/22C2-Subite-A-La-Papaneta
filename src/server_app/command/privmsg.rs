use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError, CustomError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{SharedConnectionRepo, SharedServerRepo};
use crate::server_app::{channel, client_info::ClientInfo};
use crate::server_app::{
    client_handler::ServerResponse,
    server_lib::{Server, SharedChannelRepo, SharedClientRepo},
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct PrivMsg {
    pub prefix: Option<String>, 
    pub receivers: Vec<String>,
    pub message: String,
}

impl CommandType for PrivMsg {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        let (sender_nick, from_server )= match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un privmsg.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                //Si nos llega un mensaje de privmsg de un server posiblemente haya que hacer macumbas.
                (self.prefix.clone().unwrap(), Some(connection.con_name.clone().unwrap()))
            }
            ConnectionType::User => {
                //Si su tipo de conexion es user, el usuario ya esta logeado y con nickname.
                //Es seguro hacer unwrap.
                (connection.con_name.clone().unwrap(), None)

            }
        };
        let mut results = vec![];
        for receiver in &self.receivers {
            if channel::is_channel(receiver.clone()) {
                let result = self.handle_message_to_channel(
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    sender_nick.clone(),
                    from_server.clone()
                )?;
                results.push(result);
            } else {
                let result = self.handle_message_to_client(
                    client_repository.clone(),
                    server_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    sender_nick.clone(),
                    None,
                )?;
                results.push(result);
            }
        }
        Ok(results)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        true
    }
}

impl PrivMsg {
    fn handle_message_to_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repo:SharedServerRepo,
        channel_name: String,
        message: String,
        sender_nick: String,
        from_server: Option<String>
    ) -> Result<CommandResult, BiblicalError> {
        let channels = channel_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        //A los q estan en mi server (if let de la pipe da some les mando el msj) sino armo un vec
        // de servers adyacentes en los q estan miembros del canal y brodcasteo para esos.
        match channels.get_channel_by_name(channel_name.clone()) {
            Err(_) => Ok(cr::err_nosuchnick(channel_name)),
            Ok(channel) => {
                if !channel.user_in_channel(sender_nick.clone()) {
                    return Ok(cr::err_cannotsendtochan(channel_name));
                }
                let mut servers_w_users_in_channel:Vec<String> = vec![];
                for user in &channel.clients {
                    let nickname = match user.get_nickname() {
                        None => {
                            let comment = format!("No nickname for client {:?}", user.clone());
                            return Err(BE::new(CustomError {}, &comment));
                        }
                        Some(nick) => nick.clone(),
                    };
                    if let Some(ady_sv) = user.get_ady_servername(){
                        if !servers_w_users_in_channel.contains(&ady_sv){
                            servers_w_users_in_channel.push(ady_sv);
                        }
                    }else{
                        //Si entro aca significa que el usuario del channel esta en nuestro server
                        if nickname != sender_nick {
                            self.handle_message_to_client(
                                client_repository.clone(),
                                server_repo.clone(),
                                nickname.clone(),
                                message.clone(),
                                sender_nick.clone(),
                                Some(channel_name.clone()),

                            )?;
                        }
                    }
                }
                let servers = server_repo.read().map_err(|err| -> BE { BE::new(err, "Poisoned Server Repo") })?;
                //Se que tienen que estar en el server repo xq los usuarios me llegaron de un sv ady.
                //No mandar mensaje desde donde me llego.
                for sv_name in servers_w_users_in_channel{
                    if let Some(sv) = from_server.clone(){
                        if sv_name == sv{
                            //Si el mensaje vino de un server, no brodcastear a ese server.
                            continue;
                        }
                    }
                    let server = servers.get_server_by_name(sv_name).unwrap();
                    let sender = server.sender_client.lock()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                    let msg = format!(":{} PRIVMSG {} :{}\n", sender_nick, channel_name, message);
                    sender.send(ServerResponse::Message(msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
                }

                Ok(cr::ok())
            }
        }
    }

    fn handle_message_to_client(
        &self,
        client_repository: SharedClientRepo,
        server_repo: SharedServerRepo,
        addressee_nick: String,
        message: String,
        sender_nick: String,
        channel_name: Option<String>,
    ) -> Result<CommandResult, BiblicalError> {
        let clients = client_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        match clients.get_client_by_nickname(addressee_nick.clone()) {
            Err(_) => Ok(cr::err_nosuchnick(addressee_nick)),
            Ok(client) => {
                if client.get_away_msg().is_none() {
                    self.send_message_to_client(client, message, sender_nick, channel_name, server_repo)?;
                    Ok(cr::ok())
                } else {
                    self.send_message_to_client(client, message, sender_nick, channel_name, server_repo)?;
                    Ok(cr::rpl_away(addressee_nick, client.get_away_msg().unwrap()))
                }
            }
        }
    }

    fn send_message_to_client(
        &self,
        client: &ClientInfo,
        msg: String,
        sender_nick: String,
        channel_name: Option<String>,
        server_repo: SharedServerRepo
    ) -> Result<(), BiblicalError> {
        let text = match channel_name {
            None => format!("{sender_nick}: {msg}\n"),
            Some(ch) => format!("{sender_nick} (via {}): {msg}\n", ch),
        };

        if let Some(sender) = &client.sender_client{
            sender
            .lock()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
            .send(ServerResponse::Message(text))
            .map_err(|err| -> BE { BE::new(err, "") })?;
        }else{
            //PRIVMSG AL ADY SERVER DEL CLIENT INFO.
            let ady_server_name = client.adyacent_servername.clone().unwrap();
            let servers = server_repo.read().map_err(|err| -> BE { BE::new(err, "Poisoned Server Repo") })?;
            let server = servers.get_server_by_name(ady_server_name).unwrap();
            let sender = server.sender_client.lock()
                .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            let msg = format!(":{} PRIVMSG {} :{}\n", sender_nick, client.nickname.clone().unwrap(), msg);
            sender.send(ServerResponse::Message(msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
        }
        
        Ok(())
    }
}
