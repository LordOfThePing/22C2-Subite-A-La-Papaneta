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
pub struct Part {
    pub prefix: Option<String>,
    pub channels: Vec<String>,
}

impl CommandType for Part {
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
                //Ni idea por ahora.
                let mut results = vec![];
                let user_nickname: String = self.prefix.clone().unwrap();
                println!("###########################################################");
                println!("{} has parted {:?}", user_nickname, self.channels);
                println!("###########################################################");

                for channel in &self.channels {
                    results.push(self.remove_client_from_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        channel.to_string(),
                        user_nickname.clone(),
                    )?);
                }
                (
                    Ok(results),
                    bnfgenerator::part_msg(&user_nickname, self.channels.clone()),
                )
            }
            ConnectionType::User => {
                let mut results = vec![];
                let user_nickname = connection.con_name.clone().unwrap();
                for channel in &self.channels {
                    results.push(self.remove_client_from_channel(
                        client_repository.clone(),
                        channel_repository.clone(),
                        channel.to_string(),
                        user_nickname.clone(),
                    )?);
                }
                (
                    Ok(results),
                    bnfgenerator::part_msg(&user_nickname, self.channels.clone()),
                )
            }
        };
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
        //No se parsearon canales?
        //cr::err_needmoreparams("PART".to_string())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn server_expects_response(&self) -> bool {
        false
    }
}

impl Part {
    fn remove_client_from_channel(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        channel_name: String,
        con_name: String,
    ) -> Result<CommandResult, BiblicalError> {
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        let client = clients.get_client_mut_by_nickname(con_name)?;

        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

        let mut channel_to_delete = None;
        let result;
        match channels.get_channel_mut_by_name(channel_name.clone()) {
            Ok(c) => {
                result = c.part_client(client);
                if result == cr::ok() {
                    println!("channels joined: {}", client.channels_joined);
                    if client.channels_joined > 0 {
                        client.channels_joined -= 1;
                    }
                }
                if c.is_empty() {
                    channel_to_delete = Some(c.name.clone());
                }
            }
            Err(_) => {
                return Ok(cr::err_nosuchchannel(channel_name));
            }
        }

        drop(channels);
        if let Some(name) = channel_to_delete {
            let mut channels = channel_repository
                .write()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
            channels.remove_by_name(name)?;
        }
        Ok(result)
    }
}

#[test]
fn part_msg_parts_client_from_channel() {
    use crate::server_app::channel::Channel;
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::channel_repository::ChannelRepository;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;

    let mut client_repository =
        crate::server_app::repository::client_repository::client_vector::new();
    let mut channel_repository =
        crate::server_app::repository::channel_repository::channel_map::new();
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

    let client2 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER2".to_string()),
        hostname: Some("123.332.789.100".to_string()),
        servername: Some("server".to_string()),
        realname: Some("John Holmes".to_string()),
        nickname: Some("user2".to_string()),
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

    client_repository.add_client(client1.clone());
    client_repository.add_client(client2.clone());

    let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let (ss_sender, _ss_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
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

    let mut channel = Channel::new("#channel1".to_string(), &client1, None);
    channel.add_client(&client2);
    channel_repository.add_channel(channel);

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

    assert!(channel_repository
        .read()
        .unwrap()
        .get_channel_by_name("#channel1".to_string())
        .unwrap()
        .user_in_channel("user1".to_string()));

    let mut part_msg = bnfparser::parse("PART #channel1".to_string()).unwrap();
    part_msg
        .set_connection(connection_id_client)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository,
            channel_repository.clone(),
            server_repository,
        )
        .unwrap();

    assert!(!channel_repository
        .read()
        .unwrap()
        .get_channel_by_name("#channel1".to_string())
        .unwrap()
        .user_in_channel("user1".to_string()));
}

#[test]
fn part_msg_broadcasts_to_adyacent_svs() {
    use crate::server_app::channel::Channel;
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::connection_info::ConnectionInfo;
    use crate::server_app::repository::channel_repository::ChannelRepository;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;
    use crate::server_app::utils::bnfparser;
    use std::sync::mpsc::{Receiver, Sender};
    use std::sync::RwLock;

    let mut client_repository =
        crate::server_app::repository::client_repository::client_vector::new();
    let mut channel_repository =
        crate::server_app::repository::channel_repository::channel_map::new();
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

    client_repository.add_client(client1.clone());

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

    let channel = Channel::new("#channel1".to_string(), &client1, None);
    channel_repository.add_channel(channel);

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

    let mut part_msg = bnfparser::parse(":user1 PART #channel1".to_string()).unwrap();
    part_msg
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
        ServerResponse::Message(":user1 PART #channel1\n".to_string()),
        broadcast_msg
    );
}
