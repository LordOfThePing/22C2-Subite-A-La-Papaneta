use super::{CommandType};
use crate::server_app::{biblical_error::{BiblicalError as BE}, connection_info::{ConnectionType}, utils::{bnfgenerator}, client_handler::ServerResponse}; 
use crate::command_result::{self as cr};
#[derive(Debug, PartialEq, Eq)]

pub struct SQuit {
    pub prefix: Option<String>,
    pub quitting_server: String,
    pub comment: Option<String>,
}

impl CommandType for SQuit{
    fn execute(
        &self,
        server: std::sync::Arc<std::sync::Mutex<crate::server_app::server_lib::Server>>,
        connection_repository: crate::server_app::server_lib::SharedConnectionRepo,
        client_repository: crate::server_app::server_lib::SharedClientRepo,
        _channel_repository: crate::server_app::server_lib::SharedChannelRepo,
        server_repository: crate::server_app::server_lib::SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<crate::command_result::CommandResult>, crate::server_app::biblical_error::BiblicalError> {
        let connection_r_lock = connection_repository.read()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Connection Repository")})?;
        let connection = connection_r_lock.get_connection_by_id(connection_id)?.clone();
        drop(connection_r_lock);

        let server_lock = server.lock()
                    .map_err(|err| -> BE{BE::new(err, "Poisoned Server Mutex")})?;            
        let servername = server_lock.servername.clone();
        drop(server_lock);

        match connection.con_type {
            ConnectionType::NotLogged => {
                Ok(vec![cr::err_noprivileges()])
            }
            ConnectionType::Server => {
                //If the message was received by quitting server, 
                if connection.con_name.clone().unwrap() == self.quitting_server.clone(){
                    //Remove it from connections
                    let mut connection_r_lock = connection_repository.write()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Connection Repository")})?;
                    if connection_r_lock.remove_by_id(connection_id).is_err(){};
                    drop(connection_r_lock);

                    //All clients accesed via Quitting Server should also Quit
                    let mut client_r_lock = client_repository.write()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Client Repository")})?;
                    
                    let quitting_clients_nicknames: Vec<String> = 
                        client_r_lock.as_iter()
                        .clone()
                        .filter(|client| client.adyacent_servername.clone() == Some(self.quitting_server.clone()))
                        .map(|client| client.get_nickname().unwrap())
                        .collect();
                    
                    for nick in quitting_clients_nicknames.clone(){
                        if client_r_lock.remove_by_nickname(nick, "Server Quitted".to_string()).is_err(){};
                    };

                    drop(client_r_lock);

                    //Tell other servers to also do so
                    let server_r_lock = server_repository.read()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
                    
                    for server in server_r_lock.as_iter().filter(|sv| sv.server_name != connection.con_name.clone().unwrap()){
                        let sender_lock = server.sender_client.lock()
                            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                        
                        for nick in quitting_clients_nicknames.clone() {
                            let quit_msg = bnfgenerator::quit_msg(&nick, "Server Quitted");
                            sender_lock.send(ServerResponse::Message(quit_msg))
                                .map_err(|err| -> BE{BE::new(err, "Couldn't send to server via Channel")})?;
                        }
                            
     
                    }
                    drop(server_r_lock);
                    //Remove from server repository
                    let mut server_r_lock = server_repository.write()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
                        
                    if server_r_lock.remove_by_name(self.quitting_server.clone()).is_err(){};
                    return Ok(vec![])
                }

                //If this is the server that has to quit
                if servername == self.quitting_server.clone(){
                    let squit_msg = bnfgenerator::squit_msg(self.prefix.clone(), &servername, self.comment.clone());

                    //Broadcast SQUIT to all adyacent servers
                    let server_r_lock = server_repository.read()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;       
                    for server in server_r_lock.as_iter(){
                        let sender_lock = server.sender_client.lock()
                            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                    
                        sender_lock.send(ServerResponse::Message(squit_msg.clone()))
                            .map_err(|err| -> BE{BE::new(err, "Couldn't send to server via Channel")})?;
                    }
                                    
                }
                //Othewise, pass the message on
                else {
                    let squit_msg = bnfgenerator::squit_msg(self.prefix.clone(), &self.quitting_server, self.comment.clone());
                    let server_r_lock = server_repository.read()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
                    for server in server_r_lock.as_iter(){
                        let sender_lock = server.sender_client.lock()
                            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                        sender_lock.send(ServerResponse::Message(squit_msg.clone()))
                            .map_err(|err| -> BE{BE::new(err, "Couldn't send response via channel")})?;
                    }
                }
                Ok(vec![])
            }
            ConnectionType::User => {
                let result = vec![];
                let client_r_lock = client_repository.read()
                    .map_err(|err| -> BE{BE::new(err, "Poisoned Client Repository")})?;
                
                //User must be oper to quit a server
                match client_r_lock.get_client_by_nickname(connection.con_name.unwrap()){
                    Ok(client) => {
                        if !client.is_operator(){
                            return Ok(vec![cr::err_noprivileges()])
                        }
                    }
                    Err(_) => return Ok(vec![cr::err_noclient()])
                }
                
                
                //Broadcast to all adyacent servers
                let broadcast_msg = bnfgenerator::squit_msg(self.prefix.clone(), &self.quitting_server,self.comment.clone());
                let server_r_lock = server_repository.read()
                .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
                for server in server_r_lock.as_iter(){
                    let sender_lock = server.sender_client.lock()
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                    sender_lock.send(ServerResponse::Message(broadcast_msg.clone()))
                        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
                }

                Ok(result)
            }
        }
    }

    fn server_expects_response(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        todo!()
    }
}
#[allow(unused_imports)]
#[test]
fn server_b_tells_server_a_to_quit_all_clients_from_cde_when_server_c_quits_by_error(){
    use std::{sync::{RwLock, Arc, mpsc::{Sender, Receiver}, Mutex}};
use crate::server_app::{connection_info::{ConnectionType, ConnectionInfo}, utils::bnfparser, client_handler::ServerResponse, client_info::ClientInfo, repository::{client_repository::ClientRepository, server_repository::ServerRepository, connection_repository::ConnectionRepository}, server_lib::{Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo}, server_info::ServerInfo};

/*                    
                                serverD
                                /
serverA --- serverB --- serverC             QUIT :connecton failed
                                \
                                serverE
*/

    let mut client_repository_b = crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository_b = crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository_b = crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository_b = crate::server_app::repository::server_repository::server_map::new();

    //RECORDS IN SERVER B'S CLIENT REPOSITORY
    
    //Client from serverC
    let client1 = ClientInfo{
        filepath: "".to_string(),
        username: Some("USER1".to_string()),
        hostname: Some("123.456.789.100".to_string()),
        servername: Some("serverC".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("John Backus".to_string()),
        nickname: Some("user1".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: false,
        active: true,
        channels_joined: 1,
        away_msg: None,
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client1);
    
    //Client from serverD
    let client2 = ClientInfo{
        filepath: "".to_string(),
        username: Some("USER2".to_string()),
        hostname: Some("123.456.789.102".to_string()),
        servername: Some("serverD".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("John Travolta".to_string()),
        nickname: Some("user2".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: false,
        active: true,
        channels_joined: 1,
        away_msg: None,
        quit_msg: None,
        invisible: true,
    };
    client_repository_b.add_client(client2);
    
    //Client from serverE
    let client3 = ClientInfo{
        filepath: "".to_string(),
        username: Some("USER3".to_string()),
        hostname: Some("123.456.400.100".to_string()),
        servername: Some("serverE".to_string()),
        adyacent_servername: Some("serverC".to_string()),
        realname: Some("Peter Pan".to_string()),
        nickname: Some("user3".to_string()),
        receives_notices: false,
        receives_wallops: false,
        password: Some("pass".to_string()),
        sender_client: None,
        oper: false,
        active: true,
        channels_joined: 1,
        away_msg: Some("Out for lunch".to_string()),
        quit_msg: None,
        invisible: false,
    };
    client_repository_b.add_client(client3);

    //Senders for Mocks (serverA and serverC)
    let (bc_send, _bc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
    let (ba_send, ba_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
    
    let bc_send = Arc::new(Mutex::new(bc_send));
    let ba_send = Arc::new(Mutex::new(ba_send));


    let server_c_mock = ServerInfo{
        sender_client: bc_send.clone(),
        server_name: "serverC".to_string(),
        adyacent_server_name: "serverC".to_string(),   
    };
    server_repository_b.add_server(server_c_mock);

    let connection_c_mock = ConnectionInfo{
        sender_client: bc_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverC".to_string()),
        con_pass: None,
    };
    let connection_c_id = connection_repository_b.add_connection(connection_c_mock);
    
    
    let server_a_mock = ServerInfo{
        sender_client: ba_send.clone(),
        server_name: "serverA".to_string(),
        adyacent_server_name: "serverA".to_string(),   
    };
    server_repository_b.add_server(server_a_mock);

    let connection_a_mock = ConnectionInfo{
        sender_client: ba_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverA".to_string()),
        con_pass: None,
    };
    connection_repository_b.add_connection(connection_a_mock);
    
    let client_repository_b: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository_b)));
    let channel_repository_b: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository_b)));
    let connection_repository_b: SharedConnectionRepo = Arc::new(RwLock::new(Box::new(connection_repository_b)));
    let server_repository_b: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository_b)));
    
    let server_b = Server{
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

    let mut quit_command_from_c = bnfparser::parse("QUIT :Connection Failed".to_string()).unwrap();
    quit_command_from_c
        .set_connection(connection_c_id)
        .execute(server_b, connection_repository_b, client_repository_b, channel_repository_b, server_repository_b).unwrap();
    
    let mut received_from_b = vec![];
    for _ in 0..3{
        received_from_b.push(ba_recv.recv().unwrap());
    }
   
    for recv in &received_from_b{
        println!("{:?}", recv);
    }
    assert!(received_from_b.contains(&ServerResponse::Message(":user1 QUIT :Server Quitted\n".to_string())));
    assert!(received_from_b.contains(&ServerResponse::Message(":user2 QUIT :Server Quitted\n".to_string())));
    assert!(received_from_b.contains(&ServerResponse::Message(":user3 QUIT :Server Quitted\n".to_string())));
}

#[test]
fn server_b_tells_server_a_to_quit_all_clients_from_cde_when_server_c_quits(){
    use std::{sync::{RwLock, Arc, mpsc::{Sender, Receiver}, Mutex}};
    use crate::server_app::{connection_info::{ConnectionType, ConnectionInfo}, utils::{bnfparser}, client_handler::ServerResponse, client_info::ClientInfo, repository::{client_repository::ClientRepository, server_repository::ServerRepository, connection_repository::ConnectionRepository}, server_lib::{Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo}, server_info::ServerInfo};
    
    /*                    
                                    serverD
                                    /
    serverA --- serverB --- serverC             QUIT :connecton failed
                                    \
                                    serverE
    */
    
        let mut client_repository_b = crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository_b = crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository_b = crate::server_app::repository::connection_repository::connection_map::new();
        let mut server_repository_b = crate::server_app::repository::server_repository::server_map::new();
    
        //RECORDS IN SERVER B'S CLIENT REPOSITORY
        
        //Client from serverC
        let client1 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("serverC".to_string()),
            adyacent_servername: Some("serverC".to_string()),
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
        };
        client_repository_b.add_client(client1);
        
        //Client from serverD
        let client2 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.102".to_string()),
            servername: Some("serverD".to_string()),
            adyacent_servername: Some("serverC".to_string()),
            realname: Some("John Travolta".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: true,
        };
        client_repository_b.add_client(client2);
        
        //Client from serverE
        let client3 = ClientInfo{
            filepath: "".to_string(),
            username: Some("USER3".to_string()),
            hostname: Some("123.456.400.100".to_string()),
            servername: Some("serverE".to_string()),
            adyacent_servername: Some("serverC".to_string()),
            realname: Some("Peter Pan".to_string()),
            nickname: Some("user3".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: Some("Out for lunch".to_string()),
            quit_msg: None,
            invisible: false,
        };
        client_repository_b.add_client(client3);
    
        //Senders for Mocks (serverA and serverC)
        let (bc_send, _bc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
        let (ba_send, ba_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
        
        let bc_send = Arc::new(Mutex::new(bc_send));
        let ba_send = Arc::new(Mutex::new(ba_send));
    
    
        let server_c_mock = ServerInfo{
            sender_client: bc_send.clone(),
            server_name: "serverC".to_string(),
            adyacent_server_name: "serverC".to_string(),   
        };
        server_repository_b.add_server(server_c_mock);
    
        let connection_c_mock = ConnectionInfo{
            sender_client: bc_send,
            con_type: ConnectionType::Server,
            con_name: Some("serverC".to_string()),
            con_pass: None,
        };
        let connection_c_id = connection_repository_b.add_connection(connection_c_mock);
        
        
        let server_a_mock = ServerInfo{
            sender_client: ba_send.clone(),
            server_name: "serverA".to_string(),
            adyacent_server_name: "serverA".to_string(),   
        };
        server_repository_b.add_server(server_a_mock);
    
        let connection_a_mock = ConnectionInfo{
            sender_client: ba_send,
            con_type: ConnectionType::Server,
            con_name: Some("serverA".to_string()),
            con_pass: None,
        };
        connection_repository_b.add_connection(connection_a_mock);
        
        let client_repository_b: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository_b)));
        let channel_repository_b: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository_b)));
        let connection_repository_b: SharedConnectionRepo = Arc::new(RwLock::new(Box::new(connection_repository_b)));
        let server_repository_b: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository_b)));
        
        let server_b = Server{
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
    
        let mut squit_command_from_c = bnfparser::parse("SQUIT serverC :Maintainment".to_string()).unwrap();
        squit_command_from_c
            .set_connection(connection_c_id)
            .execute(server_b, connection_repository_b, client_repository_b, channel_repository_b, server_repository_b).unwrap();
        
        let mut received_from_b = vec![];
        for _ in 0..3{
            let received = ba_recv.recv().unwrap();
            println!("{:?}", received);
            received_from_b.push(received);
        }
       
        for recv in &received_from_b{
            println!("{:?}", recv);
        }
        assert!(received_from_b.contains(&ServerResponse::Message(":user1 QUIT :Server Quitted\n".to_string())));
        assert!(received_from_b.contains(&ServerResponse::Message(":user2 QUIT :Server Quitted\n".to_string())));
        assert!(received_from_b.contains(&ServerResponse::Message(":user3 QUIT :Server Quitted\n".to_string())));
    }
    
#[test]
fn server_b_tells_server_a_and_server_c_he_quits_when_told_by_oper(){
    use std::{sync::{RwLock, Arc, mpsc::{Sender, Receiver}, Mutex}};
    use crate::server_app::{connection_info::{ConnectionType, ConnectionInfo}, utils::{bnfparser}, client_handler::ServerResponse, client_info::ClientInfo, repository::{client_repository::ClientRepository, server_repository::ServerRepository, connection_repository::ConnectionRepository}, server_lib::{Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo}, server_info::ServerInfo};
    
/*                    
                                serverD
                                /
serverA --- serverB --- serverC 
                                \
                                serverE
*/

    let mut client_repository_b = crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository_b = crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository_b = crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository_b = crate::server_app::repository::server_repository::server_map::new();

    //Client from serverC
    let client1 = ClientInfo{
        filepath: "".to_string(),
        username: Some("USER1".to_string()),
        hostname: Some("123.456.789.100".to_string()),
        servername: Some("serverC".to_string()),
        adyacent_servername: Some("serverC".to_string()),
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
    };
    client_repository_b.add_client(client1);
    

    //Senders for Mocks (serverA and serverC)
    let (bc_send, bc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
    let (ba_send, ba_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
    
    let bc_send = Arc::new(Mutex::new(bc_send));
    let ba_send = Arc::new(Mutex::new(ba_send));


    let server_c_mock = ServerInfo{
        sender_client: bc_send.clone(),
        server_name: "serverC".to_string(),
        adyacent_server_name: "serverC".to_string(),   
    };
    server_repository_b.add_server(server_c_mock);

    let connection_c_mock = ConnectionInfo{
        sender_client: bc_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverC".to_string()),
        con_pass: None,
    };
    let connection_c_id = connection_repository_b.add_connection(connection_c_mock);
    
    let server_a_mock = ServerInfo{
        sender_client: ba_send.clone(),
        server_name: "serverA".to_string(),
        adyacent_server_name: "serverA".to_string(),   
    };
    server_repository_b.add_server(server_a_mock);

    let connection_a_mock = ConnectionInfo{
        sender_client: ba_send,
        con_type: ConnectionType::Server,
        con_name: Some("serverA".to_string()),
        con_pass: None,
    };
    connection_repository_b.add_connection(connection_a_mock);
    
    let client_repository_b: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository_b)));
    let channel_repository_b: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository_b)));
    let connection_repository_b: SharedConnectionRepo = Arc::new(RwLock::new(Box::new(connection_repository_b)));
    let server_repository_b: SharedServerRepo = Arc::new(RwLock::new(Box::new(server_repository_b)));
    
    let server_b = Server{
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

    let mut quit_command_from_c = bnfparser::parse(":user1 SQUIT serverB :Mantainment".to_string()).unwrap();
    quit_command_from_c
        .set_connection(connection_c_id)
        .execute(server_b, connection_repository_b, client_repository_b, channel_repository_b, server_repository_b).unwrap();
    
    let a_received_from_b = ba_recv.recv().unwrap();
    let c_received_from_b = bc_recv.recv().unwrap();

    println!("{:?}", a_received_from_b);
    println!("{:?}", c_received_from_b);

    assert_eq!(a_received_from_b, ServerResponse::Message(":user1 SQUIT serverB :Mantainment\n".to_string()));
    assert_eq!(c_received_from_b, ServerResponse::Message(":user1 SQUIT serverB :Mantainment\n".to_string()));
}