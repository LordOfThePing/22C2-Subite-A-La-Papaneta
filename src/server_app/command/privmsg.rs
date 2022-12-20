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
        let (sender_nick, from_server) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un privmsg.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                //Si nos llega un mensaje de privmsg de un server posiblemente haya que hacer macumbas.
                (
                    self.prefix.clone().unwrap(),
                    Some(connection.con_name.clone().unwrap()),
                )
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
                let result = PrivMsg::handle_message_to_channel(
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone(),
                    receiver.clone(),
                    self.message.clone(),
                    sender_nick.clone(),
                    from_server.clone(),
                )?;
                results.push(result);
            } else {
                let result = PrivMsg::handle_message_to_client(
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
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repo: SharedServerRepo,
        channel_name: String,
        message: String,
        sender_nick: String,
        from_server: Option<String>,
    ) -> Result<CommandResult, BiblicalError> {
        let channels = channel_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        //A los q estan en mi server (if let de la pipe da some les mando el msj) sino armo un vec
        // de servers adyacentes en los q estan miembros del canal y brodcasteo para esos.
        match channels.get_channel_by_name(channel_name.clone()) {
            Err(_) => Ok(cr::err_nosuchnick(channel_name)),
            Ok(channel) => {
                if !channel.user_can_talk(&sender_nick) {
                    return Ok(cr::err_cannotsendtochan(channel_name));
                }
                let mut servers_w_users_in_channel: Vec<String> = vec![];
                for user in &channel.clients {
                    let nickname = match user.get_nickname() {
                        None => {
                            let comment = format!("No nickname for client {:?}", user.clone());
                            return Err(BE::new(CustomError {}, &comment));
                        }
                        Some(nick) => nick.clone(),
                    };
                    if let Some(ady_sv) = user.get_ady_servername() {
                        if !servers_w_users_in_channel.contains(&ady_sv) {
                            servers_w_users_in_channel.push(ady_sv);
                        }
                    } else {
                        //Si entro aca significa que el usuario del channel esta en nuestro server
                        if nickname != sender_nick {
                            PrivMsg::handle_message_to_client(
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
                let servers = server_repo
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repo") })?;
                //Se que tienen que estar en el server repo xq los usuarios me llegaron de un sv ady.
                //No mandar mensaje desde donde me llego.
                for sv_name in servers_w_users_in_channel {
                    if let Some(sv) = from_server.clone() {
                        if sv_name == sv {
                            //Si el mensaje vino de un server, no brodcastear a ese server.
                            continue;
                        }
                    }
                    let server = servers.get_server_by_name(sv_name).unwrap();
                    let sender = server
                        .sender_client
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
                    let msg = format!(":{} PRIVMSG {} :{}\n", sender_nick, channel_name, message);
                    sender
                        .send(ServerResponse::Message(msg.clone()))
                        .map_err(|err| -> BE {
                            BE::new(err, "Couldn't send to server via channel")
                        })?;
                }

                Ok(cr::ok())
            }
        }
    }

    fn handle_message_to_client(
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

        match clients.get_active_client_by_nickname(addressee_nick.clone()) {
            Err(_) => Ok(cr::err_nosuchnick(addressee_nick)),
            Ok(client) => {
                if client.get_away_msg().is_none() {
                    PrivMsg::send_message_to_client(
                        client,
                        message,
                        sender_nick,
                        channel_name,
                        server_repo,
                    )?;
                    Ok(cr::ok())
                } else {
                    PrivMsg::send_message_to_client(
                        client,
                        message,
                        sender_nick,
                        channel_name,
                        server_repo,
                    )?;
                    Ok(cr::rpl_away(addressee_nick, client.get_away_msg().unwrap()))
                }
            }
        }
    }

    fn send_message_to_client(
        client: &ClientInfo,
        msg: String,
        sender_nick: String,
        channel_name: Option<String>,
        server_repo: SharedServerRepo,
    ) -> Result<(), BiblicalError> {
        let text = match channel_name {
            None => format!("{sender_nick}: {msg}\n"),
            Some(ch) => format!("{sender_nick} (via {}): {msg}\n", ch),
        };

        if let Some(sender) = &client.sender_client {
            sender
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                .send(ServerResponse::Message(text))
                .map_err(|err| -> BE { BE::new(err, "") })?;
        } else {
            //PRIVMSG AL ADY SERVER DEL CLIENT INFO.
            let ady_server_name = client.adyacent_servername.clone().unwrap();
            let servers = server_repo
                .read()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repo") })?;
            let server = servers.get_server_by_name(ady_server_name).unwrap();
            let sender = server
                .sender_client
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
            let msg = format!(
                ":{} PRIVMSG {} :{}\n",
                sender_nick,
                client.nickname.clone().unwrap(),
                msg
            );
            sender
                .send(ServerResponse::Message(msg))
                .map_err(|err| -> BE { BE::new(err, "Couldn't send to server via channel") })?;
        }

        Ok(())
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
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;

    #[test]
    fn privmsg_to_another_user_gets_message() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let (sc_sender2, sc_receiver2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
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
            sender_client: Some(Arc::new(Mutex::new(sc_sender2))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        client_repository.add_client(client1);
        client_repository.add_client(client2);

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

        let mut priv_msg = bnfparser::parse("PRIVMSG user2 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = sc_receiver2.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message("user1: Hola\n".to_string())
        );
    }

    #[test]
    fn privmsg_to_channel_users_get_message() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let (sc_sender2, sc_receiver2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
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
            sender_client: Some(Arc::new(Mutex::new(sc_sender2))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let (sc_sender3, sc_receiver3): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let client3 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER3".to_string()),
            hostname: Some("222.222.222.232".to_string()),
            servername: Some("server".to_string()),
            realname: Some("Pedr2".to_string()),
            nickname: Some("user3".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("password3".to_string()),
            sender_client: Some(Arc::new(Mutex::new(sc_sender3))),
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
        client_repository.add_client(client3.clone());

        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client1);
        channel1.add_client(&client2);
        channel1.add_client(&client3);
        channel1.add_oper("user1".to_string());
        channel_repository.add_channel(channel1);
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

        let mut priv_msg = bnfparser::parse("PRIVMSG #channel1 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = sc_receiver2.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message("user1 (via #channel1): Hola\n".to_string())
        );
        let message_rcv = sc_receiver3.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message("user1 (via #channel1): Hola\n".to_string())
        );
    }

    #[test]
    fn privmsg_to_channel_you_are_not_in_error() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
            oper: true,
            active: true,
            channels_joined: 0,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let (sc_sender2, _sc_receiver2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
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
            sender_client: Some(Arc::new(Mutex::new(sc_sender2))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        let (sc_sender3, _sc_receiver3): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let client3 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER3".to_string()),
            hostname: Some("222.222.222.232".to_string()),
            servername: Some("server".to_string()),
            realname: Some("Pedr2".to_string()),
            nickname: Some("user3".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("password3".to_string()),
            sender_client: Some(Arc::new(Mutex::new(sc_sender3))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        client_repository.add_client(client1);
        client_repository.add_client(client2.clone());
        client_repository.add_client(client3.clone());

        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client2,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client2);
        channel1.add_client(&client3);
        channel1.add_oper("user2".to_string());
        channel1.update_mode('-', 'n', None);
        channel_repository.add_channel(channel1);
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

        let mut priv_msg = bnfparser::parse("PRIVMSG #channel1 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::err_cannotsendtochan("#channel1".to_string())]
        );
    }

    #[test]
    fn privmsg_to_user_in_another_server_gets_message() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let mut server_repository =
            crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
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
            adyacent_servername: Some("server2".to_string()),
        };
        client_repository.add_client(client1);
        client_repository.add_client(client2);

        let (ss_send2, ss_recv2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let ss_send2 = Arc::new(Mutex::new(ss_send2));

        let server_2 = ServerInfo {
            sender_client: ss_send2.clone(),
            server_name: "server2".to_string(),
            adyacent_server_name: "server2".to_string(),
        };
        server_repository.add_server(server_2);

        let connection_sv2 = ConnectionInfo {
            sender_client: ss_send2,
            con_type: ConnectionType::Server,
            con_name: Some("server2".to_string()),
            con_pass: None,
        };
        let _sv2_id = connection_repository.add_connection(connection_sv2);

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

        let mut priv_msg = bnfparser::parse("PRIVMSG user2 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = ss_recv2.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message(":user1 PRIVMSG user2 :Hola\n".to_string())
        );
    }

    #[test]
    fn privmsg_from_server_user_get_message() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let mut server_repository =
            crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let _connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
            adyacent_servername: None,
        };
        client_repository.add_client(client1);
        let (ss_send2, _ss_recv2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let ss_send2 = Arc::new(Mutex::new(ss_send2));

        let server_2 = ServerInfo {
            sender_client: ss_send2.clone(),
            server_name: "server2".to_string(),
            adyacent_server_name: "server2".to_string(),
        };
        server_repository.add_server(server_2);

        let connection_sv2 = ConnectionInfo {
            sender_client: ss_send2,
            con_type: ConnectionType::Server,
            con_name: Some("server2".to_string()),
            con_pass: None,
        };
        let sv2_id = connection_repository.add_connection(connection_sv2);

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

        let mut priv_msg = bnfparser::parse(":user2 PRIVMSG user1 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(sv2_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = sc_receiver.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message("user2: Hola\n".to_string())
        );
    }

    #[test]
    fn privmsg_to_channel_with_user_in_other_server_broadcast_message() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let mut server_repository =
            crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: None,
        });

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
            sender_client: Some(Arc::new(Mutex::new(sc_sender))),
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
            adyacent_servername: Some("server2".to_string()),
        };
        client_repository.add_client(client1.clone());
        client_repository.add_client(client2.clone());

        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client1);
        channel1.add_client(&client2);
        channel1.add_oper("user1".to_string());
        channel_repository.add_channel(channel1);

        let (ss_send2, ss_recv2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let ss_send2 = Arc::new(Mutex::new(ss_send2));

        let server_2 = ServerInfo {
            sender_client: ss_send2.clone(),
            server_name: "server2".to_string(),
            adyacent_server_name: "server2".to_string(),
        };
        server_repository.add_server(server_2);

        let connection_sv2 = ConnectionInfo {
            sender_client: ss_send2,
            con_type: ConnectionType::Server,
            con_name: Some("server2".to_string()),
            con_pass: None,
        };
        let _sv2_id = connection_repository.add_connection(connection_sv2);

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

        let mut priv_msg = bnfparser::parse("PRIVMSG #channel1 :Hola".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = ss_recv2.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message(":user1 PRIVMSG #channel1 :Hola\n".to_string())
        );
    }
}
