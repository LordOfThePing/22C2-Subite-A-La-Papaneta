use super::CommandType;
use crate::command_result::{self as cr, CommandResult, ok};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::channel::Channel;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::utils::bnfgenerator;

#[derive(Debug, PartialEq, Eq)]
pub struct Invite {
    pub prefix: Option<String>,
    pub nickname: String,
    pub channel: String,
}

impl CommandType for Invite {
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
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                return Ok(vec![cr::err_notlogged()])
            }
            ConnectionType::Server => {
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = channels.get_channel_mut_by_name(self.channel.clone()).unwrap();

                let inviter_nickname = self.prefix.as_ref().unwrap().clone();
                let clients = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client_to_invite = clients.get_client_by_nickname(self.nickname.clone()).unwrap().clone();

                channel.invite(self.nickname.clone());

                if let Some(sender) = &client_to_invite.sender_client {
                    let channel_name = self.channel.clone();
                    sender
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                        .send(ServerResponse::Message(format!("{inviter_nickname}: has invited you to channel {channel_name}\n")))
                        .map_err(|err| -> BE { BE::new(err, "") })?;
                }
                (Ok(vec![cr::rpl_inviting(self.channel.clone(), self.nickname.clone())]),
                    bnfgenerator::invite_msg(&inviter_nickname, &self.channel, &self.nickname))
            }
            ConnectionType::User => {
                let inviter_nickname = connection.con_name.as_ref().unwrap().clone();

                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = match channels.get_channel_mut_by_name(self.channel.clone()) {
                    Err(_) => return Ok(vec![cr::err_nosuchnick(self.channel.clone())]),
                    Ok(ch) => ch,
                };

                if !channel.user_in_channel(inviter_nickname.clone()) {
                    return Ok(vec![cr::err_notonchannel(self.channel.clone())])
                }
                if channel.is_invite_only() && !channel.is_oper(inviter_nickname.clone()) {
                    return Ok(vec![cr::err_chanoprivsneeded(self.channel.clone())])
                }
                if channel.user_in_channel(self.nickname.clone()) {
                    return Ok(vec![cr::err_useronchannel(self.nickname.clone(), self.channel.clone())])
                }

                channel.invite(self.nickname.clone());
                let clients = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client_to_invite = match clients.get_client_by_nickname(self.nickname.clone()) {
                    Err(_) => return Ok(vec![cr::err_nosuchnick(self.nickname.clone())]),
                    Ok(client) => client,
                };

                if let Some(sender) = &client_to_invite.sender_client{
                    let channel_name = self.channel.clone();
                    sender
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                        .send(ServerResponse::Message(format!("You received an invitation to channel {channel_name} by {inviter_nickname}!" )))
                        .map_err(|err| -> BE { BE::new(err, "") })?;
                }

                (Ok(vec![cr::rpl_inviting(self.channel.clone(), self.nickname.clone())]), bnfgenerator::invite_msg(&inviter_nickname, &self.channel, &self.nickname))
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;

        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap() && connection.con_type == ConnectionType::Server{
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
