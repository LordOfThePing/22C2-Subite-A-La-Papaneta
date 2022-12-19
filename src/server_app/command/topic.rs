use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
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
pub struct Topic {
    pub prefix: Option<String>,
    pub channel: String,
    pub topic: Option<String>,
}

impl CommandType for Topic {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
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
                //Si no esta logeado que no pueda mandar oper.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                let mut results = vec![];
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = channels.get_channel_mut_by_name(self.channel.clone())?;
                let requester_nickname = self.prefix.as_ref().unwrap().clone();

                if self.topic.is_some() {
                    results.push(channel.set_topic(self.topic.clone(), requester_nickname.clone()))
                }
                (
                    Ok(results),
                    bnfgenerator::topic_msg(&requester_nickname, &self.channel, self.topic.clone()),
                )
            }
            ConnectionType::User => {
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let mut results: Vec<CommandResult> = vec![];
                let client_name = connection.con_name.clone().unwrap();
                match channels.get_channel_mut_by_name(self.channel.clone()) {
                    Ok(chan) => match self.topic.clone() {
                        Some(t) => {
                            results.push(chan.set_topic(Some(t), client_name.clone()));
                        }
                        None => return Ok(vec![chan.show_topic(client_name)]),
                    },
                    Err(_) => {
                        return Ok(vec![cr::err_nosuchchannel(self.channel.clone())]);
                    }
                }
                (
                    Ok(results),
                    bnfgenerator::topic_msg(&client_name, &self.channel, self.topic.clone()),
                )
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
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
    fn change_topic_of_channel_correctly() {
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
        client_repository.add_client(client1.clone());
        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client1);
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
        let svmutex = Arc::new(Mutex::new(server));
        let mut topic = bnfparser::parse("TOPIC #channel1".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(connection_id)
                .execute(
                    svmutex.clone(),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone()
                )
                .unwrap(),
            vec![cr::rpl_notopic("#channel1".to_string())]
        );
        let mut topic = bnfparser::parse("TOPIC #channel1 :New TOPIC".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(connection_id)
                .execute(
                    svmutex.clone(),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone()
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let mut topic = bnfparser::parse("TOPIC #channel1".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(connection_id)
                .execute(
                    svmutex,
                    connection_repository,
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::rpl_topic(
                "#channel1".to_string(),
                "New TOPIC".to_string()
            )]
        );
    }
    #[test]
    fn topic_works_when_sent_by_server() {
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
        channel1.add_oper("user2".to_string());
        channel_repository.add_channel(channel1);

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
        let svmutex = Arc::new(Mutex::new(server));
        let mut topic =
            bnfparser::parse(":user2 TOPIC #channel1 :New topic from other server".to_string())
                .unwrap();
        assert_eq!(
            topic
                .set_connection(sv2_id)
                .execute(
                    svmutex.clone(),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone()
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let mut topic = bnfparser::parse("TOPIC #channel1".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(connection_id)
                .execute(
                    svmutex,
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone()
                )
                .unwrap(),
            vec![cr::rpl_topic(
                "#channel1".to_string(),
                "New topic from other server".to_string()
            )]
        );
    }

    #[test]
    fn topic_get_broadcasted() {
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
        channel1.add_oper("user2".to_string());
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
        let svmutex = Arc::new(Mutex::new(server));
        let mut topic = bnfparser::parse("TOPIC #channel1 :New Topic".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(connection_id)
                .execute(
                    svmutex,
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository.clone()
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let message_rcv = ss_recv2.recv().unwrap();
        assert_eq!(
            message_rcv,
            ServerResponse::Message(":user1 TOPIC #channel1 :New Topic\n".to_string())
        );
    }
}
