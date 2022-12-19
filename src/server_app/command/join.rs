use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::channel::Channel;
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
pub struct Join {
    pub prefix: Option<String>,
    pub channels: Vec<String>,
    pub keys: Vec<String>,
}

impl CommandType for Join {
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
                //Si no esta logeado que no pueda mandar join.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                //Join one at the time
                let mut results = vec![];
                let user_nickname: String = self.prefix.clone().unwrap();

                println!("###########################################################");
                println!("{} has joined {:?}", user_nickname, self.channels);
                println!("###########################################################");
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let mut client =
                    clients.get_client_mut_by_nickname(self.prefix.clone().unwrap())?;

                for i in 0..self.channels.len() {
                    let key = if self.keys.is_empty() || self.keys.len() <= i {
                        None
                    } else {
                        Some(self.keys[i].clone())
                    };
                    let c = channels.get_channel_mut_by_name(self.channels[i].clone());
                    match c {
                        Ok(channel) => {
                            client.channels_joined += 1;
                            channel.add_client(client);
                        }
                        Err(_) => {
                            client.channels_joined += 1;
                            let new_channel = Channel::new(self.channels[i].clone(), client, key);
                            channels.add_channel(new_channel);
                        }
                    }
                }
                results.push(cr::ok());
                (
                    Ok(results),
                    bnfgenerator::join_msg(
                        &user_nickname,
                        self.channels.clone(),
                        self.keys.clone(),
                    ),
                )
            }
            ConnectionType::User => {
                let mut results = vec![];
                let mut could_join_channel = vec![];
                let mut keys_of_succesful_joins = self.keys.clone();
                for i in 0..self.channels.len() {
                    let key = if self.keys.is_empty() || self.keys.len() <= i {
                        None
                    } else {
                        Some(self.keys[i].clone())
                    };
                    let (new_result, channel) = self.add_client_to_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        self.channels[i].clone(),
                        key.clone(),
                        connection.con_name.clone().unwrap(),
                    );
                    let nr = new_result?;
                    results.extend(nr);
                    match channel {
                        Some(c) => {
                            could_join_channel.push(c);
                        }
                        None => {
                            if key.is_some() {
                                keys_of_succesful_joins.remove(i);
                            }
                        }
                    }
                }

                let user_nickname = connection.con_name.clone().unwrap();
                //Only broadcast when its a success
                println!(
                    "COULD JOIN {:?} KEYS {:?}",
                    could_join_channel.clone(),
                    keys_of_succesful_joins.clone()
                );
                if could_join_channel.is_empty() {
                    return Ok(results);
                }
                (
                    Ok(results),
                    bnfgenerator::join_msg(
                        &user_nickname,
                        could_join_channel,
                        keys_of_succesful_joins,
                    ),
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

impl Join {
    fn add_client_to_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        key: Option<String>,
        con_nick: String,
    ) -> (Result<Vec<CommandResult>, BiblicalError>, Option<String>) {
        let clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") });
        match clients {
            Ok(mut client_lock) => {
                let channel_limit = client_lock.get_max_channels_per_user();
                let client = client_lock.get_client_mut_by_nickname(con_nick);
                match client {
                    Ok(client) => {
                        if client.channels_joined >= channel_limit {
                            return (Ok(vec![cr::err_toomanychannels(channel_name)]), None);
                        }
                        let channels = channel_repository
                            .write()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") });
                        match channels {
                            Ok(mut channels_lock) => {
                                let mut results = vec![];
                                let mut could_join = None;
                                match channels_lock.get_channel_mut_by_name(channel_name.clone()) {
                                    Ok(channel) => {
                                        let aux = channel.join_client(client, key);
                                        if aux == cr::ok() {
                                            client.channels_joined += 1;
                                            results.push(
                                                channel.show_topic(client.get_nickname().unwrap()),
                                            );
                                            results.push(channel.list_nicknames());
                                            could_join = Some(channel.name.clone());
                                        } else {
                                            results.push(aux);
                                        }
                                    }
                                    Err(_) => {
                                        let new_channel =
                                            Channel::new(channel_name.clone(), client, key);
                                        results.push(
                                            new_channel.show_topic(client.get_nickname().unwrap()),
                                        );
                                        results.push(new_channel.list_nicknames());
                                        channels_lock.add_channel(new_channel);
                                        could_join = Some(channel_name);
                                        client.channels_joined += 1;
                                    }
                                }
                                (Ok(results), could_join)
                            }
                            Err(e) => (Err(e), None),
                        }
                    }
                    Err(e) => (Err(e), None),
                }
            }
            Err(e) => (Err(e), None),
        }
    }
}

#[test]
fn join_msg_joins_client_to_channel() {
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;
    let mut client_repository =
        crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository = crate::server_app::repository::channel_repository::channel_map::new();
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

    client_repository.add_client(client1);

    let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let connection_id = connection_repository.add_connection(ConnectionInfo {
        sender_client: Arc::new(Mutex::new(sc_sender)),
        con_type: ConnectionType::User,
        con_name: Some("user1".to_string()),
        con_pass: None,
    });

    let client_repository: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository)));
    let channel_repository: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository)));
    let connection_repository: SharedConnectionRepo =
        Arc::new(RwLock::new(Box::new(connection_repository)));
    let server_repository: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository)));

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

    assert!(matches!(
        channel_repository
            .clone()
            .read()
            .unwrap()
            .get_channel_by_name("channel1".to_string()),
        Err(_)
    ));

    let mut join_msg = bnfparser::parse("JOIN &channel1".to_string()).unwrap();
    join_msg
        .set_connection(connection_id)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository,
            channel_repository.clone(),
            server_repository,
        )
        .unwrap();

    assert!(matches!(
        channel_repository
            .clone()
            .read()
            .unwrap()
            .get_channel_by_name("&channel1".to_string()),
        Ok(_)
    ));
}

#[test]
fn join_msg_joins_channel_to_channel() {
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;

    let mut client_repository =
        crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository = crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository =
        crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository = crate::server_app::repository::server_repository::server_map::new();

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

    client_repository.add_client(client1);

    let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let (ss_send2, _ss_recv2): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let ss_send2 = Arc::new(Mutex::new(ss_send2));

    let (ss_send3, _ss_recv3): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let ss_send3 = Arc::new(Mutex::new(ss_send3));

    let _connection_id = connection_repository.add_connection(ConnectionInfo {
        sender_client: Arc::new(Mutex::new(sc_sender)),
        con_type: ConnectionType::User,
        con_name: Some("user1".to_string()),
        con_pass: None,
    });

    let server_2 = ServerInfo {
        sender_client: ss_send2.clone(),
        server_name: "server2".to_string(),
        adyacent_server_name: "server2".to_string(),
    };
    server_repository.add_server(server_2);

    let server_3 = ServerInfo {
        sender_client: ss_send3.clone(),
        server_name: "server3".to_string(),
        adyacent_server_name: "server3".to_string(),
    };
    server_repository.add_server(server_3);

    let connection_sv2 = ConnectionInfo {
        sender_client: ss_send2,
        con_type: ConnectionType::Server,
        con_name: Some("server2".to_string()),
        con_pass: None,
    };
    let sv2_id = connection_repository.add_connection(connection_sv2);

    let connection_sv3 = ConnectionInfo {
        sender_client: ss_send3,
        con_type: ConnectionType::Server,
        con_name: Some("server3".to_string()),
        con_pass: None,
    };
    let _sv3_id = connection_repository.add_connection(connection_sv3);

    let client_repository: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository)));
    let channel_repository: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository)));
    let connection_repository: SharedConnectionRepo =
        Arc::new(RwLock::new(Box::new(connection_repository)));
    let server_repository: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository)));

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

    assert_eq!(
        None,
        client_repository
            .clone()
            .read()
            .unwrap()
            .get_client_by_nickname("user1".to_string())
            .unwrap()
            .get_away_msg()
    );

    let mut join_msg = bnfparser::parse(":user1 JOIN &channel1".to_string()).unwrap();
    assert_eq!(
        join_msg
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
    let binding = channel_repository.read().unwrap();
    let chan = binding
        .get_channel_by_name("&channel1".to_string())
        .unwrap();
    assert!(chan.user_in_channel("user1".to_string()))
}

#[test]
fn join_msg_broadcasts_to_adyacent_svs() {
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;

    let mut client_repository =
        crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository = crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository =
        crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository = crate::server_app::repository::server_repository::server_map::new();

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

    client_repository.add_client(client1);

    let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let (ss_sender, ss_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let ss_sender = Arc::new(Mutex::new(ss_sender));

    let connection_id_client = connection_repository.add_connection(ConnectionInfo {
        sender_client: Arc::new(Mutex::new(sc_sender)),
        con_type: ConnectionType::User,
        con_name: Some("user1".to_string()),
        con_pass: None,
    });

    /*let connection_id_sv = */
    connection_repository.add_connection(ConnectionInfo {
        sender_client: ss_sender.clone(),
        con_type: ConnectionType::Server,
        con_name: Some("server2".to_string()),
        con_pass: None,
    });

    server_repository.add_server(ServerInfo {
        sender_client: ss_sender,
        server_name: "server2".to_string(),
        adyacent_server_name: "server2".to_string(),
    });

    let client_repository: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository)));
    let channel_repository: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository)));
    let connection_repository: SharedConnectionRepo =
        Arc::new(RwLock::new(Box::new(connection_repository)));
    let server_repository: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository)));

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

    let mut join_msg = bnfparser::parse("JOIN #channel1 pass".to_string()).unwrap();
    join_msg
        .set_connection(connection_id_client)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository,
            channel_repository.clone(),
            server_repository,
        )
        .unwrap();

    let broadcast_msg = ss_receiver.recv().unwrap();

    assert_eq!(
        ServerResponse::Message(":user1 JOIN #channel1 pass\n".to_string()),
        broadcast_msg
    );
}
