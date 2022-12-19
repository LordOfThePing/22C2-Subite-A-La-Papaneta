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
use crate::server_app::utils::bnfgenerator;

#[derive(Debug, PartialEq, Eq)]
pub struct Invite {
    pub prefix: Option<String>,
    pub nickname: String,
    pub channel: String,
}

impl CommandType for Invite {
    /// esta funcion ejecuta execute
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
            ConnectionType::NotLogged => return Ok(vec![cr::err_notlogged()]),
            ConnectionType::Server => {
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = channels
                    .get_channel_mut_by_name(self.channel.clone())
                    .unwrap();

                let inviter_nickname = self.prefix.as_ref().unwrap().clone();
                let clients = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client_to_invite = clients
                    .get_client_by_nickname(self.nickname.clone())
                    .unwrap()
                    .clone();

                channel.invite(self.nickname.clone());

                if let Some(sender) = &client_to_invite.sender_client {
                    let channel_name = self.channel.clone();
                    sender
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                        .send(ServerResponse::Result(vec![cr::rpl_youwereinvited(
                            channel_name,
                            inviter_nickname.clone(),
                        )]))
                        .map_err(|err| -> BE { BE::new(err, "") })?;
                }
                (
                    Ok(vec![cr::rpl_inviting(
                        self.nickname.clone(),
                        self.channel.clone(),
                    )]),
                    bnfgenerator::invite_msg(&inviter_nickname, &self.nickname, &self.channel),
                )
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
                    return Ok(vec![cr::err_notonchannel(self.channel.clone())]);
                }
                if channel.is_invite_only() && !channel.is_oper(inviter_nickname.clone()) {
                    return Ok(vec![cr::err_chanoprivsneeded(self.channel.clone())]);
                }
                if channel.user_in_channel(self.nickname.clone()) {
                    return Ok(vec![cr::err_useronchannel(
                        self.nickname.clone(),
                        self.channel.clone(),
                    )]);
                }

                channel.invite(self.nickname.clone());
                let clients = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client_to_invite = match clients.get_client_by_nickname(self.nickname.clone()) {
                    Err(_) => return Ok(vec![cr::err_nosuchnick(self.nickname.clone())]),
                    Ok(client) => client,
                };

                if let Some(sender) = &client_to_invite.sender_client {
                    let channel_name = self.channel.clone();
                    sender
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                        .send(ServerResponse::Result(vec![cr::rpl_youwereinvited(
                            channel_name,
                            inviter_nickname.clone(),
                        )]))
                        .map_err(|err| -> BE { BE::new(err, "") })?;
                }

                (
                    Ok(vec![cr::rpl_inviting(
                        self.nickname.clone(),
                        self.channel.clone(),
                    )]),
                    bnfgenerator::invite_msg(&inviter_nickname, &self.nickname, &self.channel),
                )
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && connection.con_type == ConnectionType::Server
            {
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

#[cfg(test)]
mod test {
    use crate::command_result::{self as cr};

    use crate::server_app::connection_info::ConnectionType;
    use crate::server_app::server_lib::{
        Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
    };

    use std::sync::{Arc, Mutex};

    use crate::server_app::client_handler::ServerResponse;

    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::channel_repository::ChannelRepository;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;

    use crate::server_app::channel::Channel;
    use crate::server_app::client_info::ClientInfo;
    #[test]
    fn invite_msg_user_receives_invitation() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let client1 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("server".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let client2 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("222.222.222.222".to_string()),
            servername: Some("server".to_string()),
            realname: Some("Pedro javier".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("password".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        client_repository.add_client(client1.clone());
        client_repository.add_client(client2.clone());

        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client1);
        channel1.add_oper("user1".to_string());
        channel1.update_mode('+', 'l', Some("20".to_string())); //20 people limit
        channel1.update_mode('+', 't', Some("20".to_string())); //topic change oper only
        channel1.update_mode('+', 'i', None); //invite only
        channel1.set_topic(Some("test-topic".to_string()), "user1".to_string()); //topic

        channel_repository.add_channel(channel1);

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender)),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

        let client_repository: SharedClientRepo =
            Arc::new(RwLock::new(Box::new(client_repository)));
        let channel_repository: SharedChannelRepo =
            Arc::new(RwLock::new(Box::new(channel_repository)));
        let connection_repository: SharedConnectionRepo =
            Arc::new(RwLock::new(Box::new(connection_repository)));
        let server_repository: SharedServerRepo =
            Arc::new(RwLock::new(Box::new(server_repository)));

        let server = Server {
            addresses: vec![String::from("0.0.0.0")],
            clients: client_repository.clone(),
            channels: channel_repository.clone(),
            connections: connection_repository.clone(),
            servers_connected: server_repository.clone(),
            num_of_workers: 4,
            password_to_connect: None,
            server_principal: None,
            servername: String::from("server"),
            name_server_principal: None,
        };

        let mut away_msg = bnfparser::parse("INVITE user2 #channel1".to_string()).unwrap();
        assert_eq!(
            away_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::rpl_inviting(
                "user2".to_string(),
                "#channel1".to_string()
            )]
        );
        assert_eq!(
            cr::ok(),
            channel_repository
                .write()
                .unwrap()
                .get_channel_mut_by_name("#channel1".to_string())
                .unwrap()
                .join_client(&client2, Some("testKey".to_string()))
        );
    }
}
