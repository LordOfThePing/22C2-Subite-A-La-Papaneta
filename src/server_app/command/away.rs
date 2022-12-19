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
pub struct Away {
    pub prefix: Option<String>,
    pub message: String,
}

impl CommandType for Away {
    fn server_expects_response(&self) -> bool {
        false
    }

    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un away.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut results = vec![];
                let client = clients.get_client_mut_by_nickname(self.prefix.clone().unwrap())?;

                if client.get_away_msg().is_some() {
                    client.set_away_msg(None);
                    results.push(cr::rpl_unaway());
                } else {
                    client.set_away_msg(Some(self.message.clone()));
                    results.push(cr::rpl_nowaway());
                }

                (
                    Ok(results),
                    bnfgenerator::away_msg(&self.prefix.clone().unwrap(), &self.message),
                )
            }
            ConnectionType::User => {
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let mut results = vec![];
                //Es seguro hacer unwrap
                let client =
                    clients.get_client_mut_by_nickname(connection.con_name.clone().unwrap())?;
                if client.get_away_msg().is_some() {
                    client.set_away_msg(None);
                    results.push(cr::rpl_unaway());
                } else {
                    client.set_away_msg(Some(self.message.clone()));
                    results.push(cr::rpl_nowaway());
                }

                (
                    Ok(results),
                    bnfgenerator::away_msg(&connection.con_name.clone().unwrap(), &self.message),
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
}
#[test]
fn away_msg_sets_client_as_away() {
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

    let mut away_msg = bnfparser::parse("AWAY :out for lunch".to_string()).unwrap();
    away_msg
        .set_connection(connection_id)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository.clone(),
            channel_repository,
            server_repository,
        )
        .unwrap();

    assert_eq!(
        Some("out for lunch".to_string()),
        client_repository
            .read()
            .unwrap()
            .get_client_by_nickname("user1".to_string())
            .unwrap()
            .get_away_msg()
    );
}

#[test]
fn away_msg_sets_client_as_present_is_away() {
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
        away_msg: Some("out for lunch".to_string()),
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

    assert_eq!(
        Some("out for lunch".to_string()),
        client_repository
            .read()
            .unwrap()
            .get_client_by_nickname("user1".to_string())
            .unwrap()
            .get_away_msg()
    );

    let mut away_msg = bnfparser::parse("AWAY".to_string()).unwrap();
    away_msg
        .set_connection(connection_id)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository.clone(),
            channel_repository,
            server_repository,
        )
        .unwrap();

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
}

#[test]
fn away_works_when_sent_by_server() {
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

    let mut away_msg = bnfparser::parse(":user1 AWAY :out for lunch".to_string()).unwrap();
    away_msg
        .set_connection(sv2_id)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository.clone(),
            channel_repository,
            server_repository,
        )
        .unwrap();

    assert_eq!(
        Some("out for lunch".to_string()),
        client_repository
            .read()
            .unwrap()
            .get_client_by_nickname("user1".to_string())
            .unwrap()
            .get_away_msg()
    );
}

#[test]
fn away_broadcasts_to_ady_svs() {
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

    let (ss_send3, ss_recv3): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let ss_send3 = Arc::new(Mutex::new(ss_send3));

    let connection_id = connection_repository.add_connection(ConnectionInfo {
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
    let _sv2_id = connection_repository.add_connection(connection_sv2);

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

    let mut away_msg = bnfparser::parse("AWAY :out for lunch".to_string()).unwrap();
    away_msg
        .set_connection(connection_id)
        .execute(
            Arc::new(Mutex::new(server)),
            connection_repository,
            client_repository.clone(),
            channel_repository,
            server_repository,
        )
        .unwrap();

    let broadcast_msg = ss_recv3.recv().unwrap();

    assert_eq!(
        broadcast_msg,
        ServerResponse::Message(":user1 AWAY :out for lunch\n".to_string())
    );
}
