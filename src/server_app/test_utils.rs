
//! Mocks and Setups for testing
use std::sync::{
    mpsc::{Receiver, Sender},
    Arc, Mutex, RwLock,
};

use crate::server_app::{
    client_handler::ServerResponse,
    client_info::ClientInfo,
    connection_info::{ConnectionInfo, ConnectionType},
    repository::{
        client_repository::ClientRepository, connection_repository::ConnectionRepository,
        server_repository::ServerRepository,
    },
    server_info::ServerInfo,
    server_lib::{
        Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
    },
};

pub struct MockServer {
    pub name: String,
    pub receiver: Receiver<ServerResponse>,
    pub con_id: usize,
}
pub struct MockClient {
    pub client_info: ClientInfo,
    pub receiver: Receiver<ServerResponse>,
    pub con_id: usize,
}

type TestInit = (
    Arc<Mutex<Server>>,
    MockServer,
    MockServer,
    MockClient,
    SharedClientRepo,
    SharedChannelRepo,
    SharedServerRepo,
    SharedConnectionRepo,
);
type TestInit2 = (
    Arc<Mutex<Server>>,
    MockServer,
    MockServer,
    MockClient,
    MockClient,
    SharedClientRepo,
    SharedChannelRepo,
    SharedServerRepo,
    SharedConnectionRepo,
);

pub fn init() -> TestInit {
    /*
                                        serverD
                                        /  4
        serverA --- serverB --- serverC
            1           |           3   \
                        2              serverE
                                        5
    */

    let mut client_repository_b =
        crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository_b =
        crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository_b =
        crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository_b =
        crate::server_app::repository::server_repository::server_map::new();

    //Client1 from serverA
    let client1 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER1".to_string()),
        hostname: Some("123.456.789.100".to_string()),
        servername: Some("serverA".to_string()),
        adyacent_servername: Some("serverA".to_string()),
        realname: Some("John Backus".to_string()),
        nickname: Some("user1".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client1);

    //Senders for Client2
    let (sc2_send, sc2_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let sc2_send = Arc::new(Mutex::new(sc2_send));

    //Client2 from serverB
    let client2 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER2".to_string()),
        hostname: Some("123.123.789.100".to_string()),
        servername: Some("serverB".to_string()),
        adyacent_servername: Some("serverB".to_string()),
        realname: Some("Meryl Parker".to_string()),
        nickname: Some("user2".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: Some(sc2_send.clone()),
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };

    client_repository_b.add_client(client2.clone());

    let connection_id_client2 = connection_repository_b.add_connection(ConnectionInfo {
        sender_client: sc2_send,
        con_type: ConnectionType::User,
        con_name: Some("user2".to_string()),
        con_pass: Some("pass".to_string()),
    });

    //Client3 from serverC
    let client3 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER3".to_string()),
        hostname: Some("444.123.789.100".to_string()),
        servername: Some("serverC".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Alice Backus".to_string()),
        nickname: Some("user3".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client3);

    //Client4 from serverD
    let client4 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER4".to_string()),
        hostname: Some("123.456.223.100".to_string()),
        servername: Some("serverD".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Peter Axe".to_string()),
        nickname: Some("user4".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client4);

    //Client5 from serverE
    let client5 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER5".to_string()),
        hostname: Some("562.456.223.100".to_string()),
        servername: Some("serverE".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Peter Jones".to_string()),
        nickname: Some("user5".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client5);

    //Senders for Mocks (serverA and serverC)
    let (bc_send, bc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let (ba_send, ba_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let bc_send = Arc::new(Mutex::new(bc_send));
    let ba_send = Arc::new(Mutex::new(ba_send));

    let server_c_mock = ServerInfo {
        sender_client: bc_send.clone(),
        server_name: "serverC".to_string(),
        adyacent_server_name: "serverC".to_string(),
    };
    server_repository_b.add_server(server_c_mock);

    let connection_c_mock = ConnectionInfo {
        sender_client: bc_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverC".to_string()),
        con_pass: None,
    };
    let connection_c_id = connection_repository_b.add_connection(connection_c_mock);

    let server_a_mock = ServerInfo {
        sender_client: ba_send.clone(),
        server_name: "serverA".to_string(),
        adyacent_server_name: "serverA".to_string(),
    };
    server_repository_b.add_server(server_a_mock);

    let connection_a_mock = ConnectionInfo {
        sender_client: ba_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverA".to_string()),
        con_pass: None,
    };
    let connection_a_id = connection_repository_b.add_connection(connection_a_mock);

    let client_repository_b: SharedClientRepo =
        Arc::new(RwLock::new(Box::new(client_repository_b)));
    let channel_repository_b: SharedChannelRepo =
        Arc::new(RwLock::new(Box::new(channel_repository_b)));
    let connection_repository_b: SharedConnectionRepo =
        Arc::new(RwLock::new(Box::new(connection_repository_b)));
    let server_repository_b: SharedServerRepo =
        Arc::new(RwLock::new(Box::new(server_repository_b)));

    let server_b = Server {
        addresses: vec![String::from("0.0.0.0")],
        clients: client_repository_b.clone(),
        channels: channel_repository_b.clone(),
        connections: connection_repository_b.clone(),
        servers_connected: server_repository_b.clone(),
        num_of_workers: 4,
        password_to_connect: None,
        server_principal: None,
        servername: String::from("serverB"),
        name_server_principal: None,
    };

    let server_b = Arc::new(Mutex::new(server_b));

    let mock_sv_a = MockServer {
        name: "serverA".to_string(),
        receiver: ba_recv,
        con_id: connection_a_id,
    };
    let mock_sv_c = MockServer {
        name: "serverC".to_string(),
        receiver: bc_recv,
        con_id: connection_c_id,
    };

    let mock_c2 = MockClient {
        client_info: client2,
        receiver: sc2_recv,
        con_id: connection_id_client2,
    };

    (
        server_b,
        mock_sv_a,
        mock_sv_c,
        mock_c2,
        client_repository_b.clone(),
        channel_repository_b.clone(),
        server_repository_b.clone(),
        connection_repository_b.clone(),
    )
}

pub fn init2() -> TestInit2 {
    /*
                                        serverD
                                        /  4
        serverA --- serverB --- serverC
            1           /\          3   \
                       2 6            serverE
                                        5
    */

    let mut client_repository_b =
        crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository_b =
        crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository_b =
        crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository_b =
        crate::server_app::repository::server_repository::server_map::new();

    //Client1 from serverA
    let client1 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER1".to_string()),
        hostname: Some("123.456.789.100".to_string()),
        servername: Some("serverA".to_string()),
        adyacent_servername: Some("serverA".to_string()),
        realname: Some("John Backus".to_string()),
        nickname: Some("user1".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client1);

    //Senders for Client2
    let (sc2_send, sc2_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let sc2_send = Arc::new(Mutex::new(sc2_send));

    //Client2 from serverB
    let client2 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER2".to_string()),
        hostname: Some("123.123.789.100".to_string()),
        servername: Some("serverB".to_string()),
        adyacent_servername: Some("serverB".to_string()),
        realname: Some("Meryl Parker".to_string()),
        nickname: Some("user2".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: Some(sc2_send.clone()),
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };

    client_repository_b.add_client(client2.clone());

    let connection_id_client2 = connection_repository_b.add_connection(ConnectionInfo {
        sender_client: sc2_send,
        con_type: ConnectionType::User,
        con_name: Some("user2".to_string()),
        con_pass: Some("pass".to_string()),
    });

    //Client3 from serverC
    let client3 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER3".to_string()),
        hostname: Some("444.123.789.100".to_string()),
        servername: Some("serverC".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Alice Backus".to_string()),
        nickname: Some("user3".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client3);

    //Client4 from serverD
    let client4 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER4".to_string()),
        hostname: Some("123.456.223.100".to_string()),
        servername: Some("serverD".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Peter Axe".to_string()),
        nickname: Some("user4".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client4);

    //Client5 from serverE
    let client5 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER5".to_string()),
        hostname: Some("562.456.223.100".to_string()),
        servername: Some("serverE".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Peter Jones".to_string()),
        nickname: Some("user5".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client5);

    //Senders for Client6
    let (sc6_send, sc6_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let sc6_send = Arc::new(Mutex::new(sc6_send));

    //Client6 from serverB
    let client6 = ClientInfo {
        filepath: "".to_string(),
        username: Some("USER6".to_string()),
        hostname: Some("562.777.223.100".to_string()),
        servername: Some("serverB".to_string()),
        adyacent_servername: None,
        realname: Some("Juan Calles".to_string()),
        nickname: Some("user6".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: Some(sc6_send.clone()),
        oper: true,
        active: true,
        channels_joined: 0,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client6.clone());

    let connection_id_client6 = connection_repository_b.add_connection(ConnectionInfo {
        sender_client: sc6_send,
        con_type: ConnectionType::User,
        con_name: Some("user6".to_string()),
        con_pass: Some("pass".to_string()),
    });

    //Senders for Mocks (serverA and serverC)
    let (bc_send, bc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();
    let (ba_send, ba_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) =
        std::sync::mpsc::channel();

    let bc_send = Arc::new(Mutex::new(bc_send));
    let ba_send = Arc::new(Mutex::new(ba_send));

    let server_c_mock = ServerInfo {
        sender_client: bc_send.clone(),
        server_name: "serverC".to_string(),
        adyacent_server_name: "serverC".to_string(),
    };
    server_repository_b.add_server(server_c_mock);

    let connection_c_mock = ConnectionInfo {
        sender_client: bc_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverC".to_string()),
        con_pass: None,
    };
    let connection_c_id = connection_repository_b.add_connection(connection_c_mock);

    let server_a_mock = ServerInfo {
        sender_client: ba_send.clone(),
        server_name: "serverA".to_string(),
        adyacent_server_name: "serverA".to_string(),
    };
    server_repository_b.add_server(server_a_mock);

    let connection_a_mock = ConnectionInfo {
        sender_client: ba_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverA".to_string()),
        con_pass: None,
    };
    let connection_a_id = connection_repository_b.add_connection(connection_a_mock);

    let client_repository_b: SharedClientRepo =
        Arc::new(RwLock::new(Box::new(client_repository_b)));
    let channel_repository_b: SharedChannelRepo =
        Arc::new(RwLock::new(Box::new(channel_repository_b)));
    let connection_repository_b: SharedConnectionRepo =
        Arc::new(RwLock::new(Box::new(connection_repository_b)));
    let server_repository_b: SharedServerRepo =
        Arc::new(RwLock::new(Box::new(server_repository_b)));

    let server_b = Server {
        addresses: vec![String::from("0.0.0.0")],
        clients: client_repository_b.clone(),
        channels: channel_repository_b.clone(),
        connections: connection_repository_b.clone(),
        servers_connected: server_repository_b.clone(),
        num_of_workers: 4,
        password_to_connect: None,
        server_principal: None,
        servername: String::from("serverB"),
        name_server_principal: None,
    };

    let server_b = Arc::new(Mutex::new(server_b));

    let mock_sv_a = MockServer {
        name: "serverA".to_string(),
        receiver: ba_recv,
        con_id: connection_a_id,
    };
    let mock_sv_c = MockServer {
        name: "serverC".to_string(),
        receiver: bc_recv,
        con_id: connection_c_id,
    };

    let mock_c2 = MockClient {
        client_info: client2,
        receiver: sc2_recv,
        con_id: connection_id_client2,
    };

    let mock_c6 = MockClient {
        client_info: client6,
        receiver: sc6_recv,
        con_id: connection_id_client6,
    };

    (
        server_b,
        mock_sv_a,
        mock_sv_c,
        mock_c2,
        mock_c6,
        client_repository_b.clone(),
        channel_repository_b.clone(),
        server_repository_b.clone(),
        connection_repository_b.clone(),
    )
}
