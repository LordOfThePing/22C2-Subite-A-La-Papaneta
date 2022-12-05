use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::client_info::ClientInfo;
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
pub struct User {
    pub prefix: Option<String>,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
}

impl CommandType for User {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado y me llega un mensaje user lo logeo y agrego a client info.
                if connection.con_name.is_none() {
                    return Ok(vec![cr::err_nonickname()]);
                }
                if connection.con_pass.is_none() {
                    return Ok(vec![cr::err_nopassword()]);
                }
                //Creo un nuevo client info.
                let sender_client = connection.sender_client.clone();
                let mut new_client = ClientInfo::new(sender_client);
                new_client.set_password(connection.con_pass.clone());
                new_client.set_nickname(connection.con_name.clone());
                let result = new_client.set_username(
                    self.username.clone(),
                    self.hostname.clone(),
                    self.servername.clone(),
                    self.realname.clone(),
                );
                if result == cr::ok() {
                    let mut clients = client_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                    clients.add_client(new_client);
                    connection.con_type = ConnectionType::User;
                }

                (Ok(vec![result]), 
                bnfgenerator::user_msg(
                    &connection.con_name.clone().unwrap(), 
                    &self.username,
                    &self.hostname,
                    &self.servername, 
                    &self.realname))   
            }
            ConnectionType::Server => {
                //Si me lo manda un server wasu wasol (Por ahora le dejamos eso)
                let client_nickname = self.prefix.clone().unwrap();
                println!("###########################################################");
                println!("New user: {} {} {} {} {}:", client_nickname, self.username, self.hostname, self.servername, self.realname);
                println!("###########################################################");
                
                let mut client_r_lock = client_repository.write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                
                match client_r_lock.get_client_by_nickname(client_nickname.clone()){
                    Ok(_) => {
                        return Ok(vec![cr::err_nickcollision(client_nickname)])},
                    Err(_) => {
                        let new_dummy_client = ClientInfo{
                            filepath: "file/remote-clients.csv".to_string(),
                            username: Some(self.username.clone()),
                            hostname: Some(self.hostname.clone()),
                            adyacent_servername: Some(connection.con_name.clone().unwrap()),
                            servername: Some(self.servername.clone()),
                            realname: Some(self.realname.clone()),
                            nickname: Some(self.prefix.clone().unwrap()),
                            receives_notices: false,
                            receives_wallops: false,
                            password: None,
                            sender_client: None,
                            oper: false,
                            active: true,
                            channels_joined: 0,
                            away_msg: None,
                            quit_msg: None,
                            invisible: false,
                        };
                        
                        client_r_lock.add_client(new_dummy_client);
                        (Ok(vec![cr::ok()]),
                            bnfgenerator::user_msg(
                                &client_nickname, 
                                &self.username,
                                &self.hostname,
                                &self.servername, 
                                &self.realname))
                    }
                }
            }
            ConnectionType::User => {
                //Si un user ya logeado me manda un user le digo que ya se registro
                return Ok(vec![cr::err_alreadyregistred()])
            }
        };

        //Broadcast to other servers
        let server_r_lock = _server_repository
        .read()
        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
        
        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap(){
                continue;
            }            
            let sender = server.sender_client.lock()
            .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            sender.send(ServerResponse::Message(broadcast_msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
        }
        //println!("result: {:?}", result);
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
mod test{
    use std::sync::{mpsc::{Receiver, Sender}, Arc, Mutex, RwLock};

    use crate::command_result::{self as cr};

    use crate::server_app::{server_lib::{Server, SharedClientRepo, SharedChannelRepo, SharedServerRepo, SharedConnectionRepo}, client_handler::ServerResponse, repository::{client_repository::ClientRepository, server_repository::ServerRepository, connection_repository::ConnectionRepository}, client_info::ClientInfo, connection_info::{ConnectionType, ConnectionInfo}, server_info::ServerInfo, utils::{bnfparser}};
/*                    
                                serverD
                                /  4
serverA --- serverB --- serverC 
    1           |           3   \
                2              serverE
                                   5
*/
    struct MockServer {
        _name: String,
        _receiver: Receiver<ServerResponse>,
        _con_id: usize,
    }
    struct MockClient {
        _client_info: ClientInfo,
        _receiver: Receiver<ServerResponse>,
        _con_id: usize,
    }

   fn init() -> (Arc<Mutex<Server>>, MockServer, MockServer, MockClient,
    SharedClientRepo,SharedChannelRepo, SharedServerRepo, SharedConnectionRepo){
    
    let mut client_repository_b = crate::server_app::repository::client_repository::client_vector::new();
    let channel_repository_b = crate::server_app::repository::channel_repository::channel_map::new();
    let mut connection_repository_b = crate::server_app::repository::connection_repository::connection_map::new();
    let mut server_repository_b = crate::server_app::repository::server_repository::server_map::new();
    
    //Client1 from serverA
    let client1 = ClientInfo{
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
    let (sc2_send, sc2_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
    let sc2_send = Arc::new(Mutex::new(sc2_send));

    //Client2 from serverB
    let client2 = ClientInfo{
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
         con_pass: Some("pass".to_string()) });

    //Client3 from serverC
    let client3 = ClientInfo{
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
    let client4 = ClientInfo{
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
    let client5 = ClientInfo{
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
    let connection_a_id = connection_repository_b.add_connection(connection_a_mock);
    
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
    
    let mock_sv_a = MockServer{
        _name: "serverA".to_string(),
        _receiver: ba_recv,
        _con_id: connection_a_id,
    };
    let mock_sv_c = MockServer{
        _name: "serverC".to_string(),
        _receiver: bc_recv,
        _con_id: connection_c_id,
    };

    let mock_c2 = MockClient{
        _client_info: client2,
        _receiver: sc2_recv,
        _con_id: connection_id_client2,
    };

    (server_b, mock_sv_a, mock_sv_c, mock_c2,
        client_repository_b.clone(), channel_repository_b.clone(),
        server_repository_b.clone(), connection_repository_b.clone())

   }


   #[test]
   fn user_works_if_sent_by_user(){
        let (server_b, 
            _mock_sv_a, 
            _mock_sv_c, 
            _client1, 
            client_repository_b,
            channel_repository_b, 
            server_repository_b, 
            connection_repository_b)= init();
        
            let (sender, _receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
            let s = Arc::new(Mutex::new(sender)); 

            let conn_id = connection_repository_b.write().unwrap()
                .add_connection(ConnectionInfo{
                    sender_client: s,
                    con_type: ConnectionType::NotLogged,
                    con_name: Some("usernew".to_string()),
                    con_pass: Some("pass".to_string()),
                });
            let mut user_msg = bnfparser::parse("USER u1 u2 u3 :rn".to_string()).unwrap();    
            assert_eq!(
                user_msg.set_connection(conn_id)
                    .execute(server_b, 
                            connection_repository_b,  
                            client_repository_b.clone(),  
                            channel_repository_b.clone(), 
                            server_repository_b).unwrap(),
                vec![cr::ok()]
            ); 
   }
    #[test]
   fn user_works_if_sent_by_server(){
        let (server_b, 
            _mock_sv_a, 
            _mock_sv_c, 
            _client1, 
            client_repository_b,
            channel_repository_b, 
            server_repository_b, 
            connection_repository_b)= init();
        
            let (sender, _receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
            let s = Arc::new(Mutex::new(sender)); 

            
            let mut user_msg = bnfparser::parse(":usernew USER u1 u2 u3 :rn".to_string()).unwrap();    
            assert_eq!(
                user_msg.set_connection(_mock_sv_c._con_id)
                    .execute(server_b, 
                            connection_repository_b,  
                            client_repository_b.clone(),  
                            channel_repository_b.clone(), 
                            server_repository_b).unwrap(),
                vec![cr::ok()]
            ); 
   }
    #[test]
    fn user_broadcast(){
            let (server_b, 
                _mock_sv_a, 
                _mock_sv_c, 
                _client1, 
                client_repository_b,
                channel_repository_b, 
                server_repository_b, 
                connection_repository_b)= init();
            
                let (sender, _receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) = std::sync::mpsc::channel();
                let s = Arc::new(Mutex::new(sender)); 

                let connection_c_mock = connection_repository_b.write().unwrap()
                    .add_connection(ConnectionInfo{
                        sender_client: s,
                        con_type: ConnectionType::NotLogged,
                        con_name: Some("usernew".to_string()),
                        con_pass: Some("pass".to_string()),
                    });
                let mut user_msg = bnfparser::parse("USER u1 u2 u3 :rn".to_string()).unwrap();    
                user_msg.set_connection(connection_c_mock)
                    .execute(server_b, 
                            connection_repository_b,  
                            client_repository_b.clone(),  
                            channel_repository_b.clone(), 
                            server_repository_b).unwrap(); 

                let recv_by_a = _mock_sv_a._receiver.recv().unwrap();
                assert_eq!(
                    ServerResponse::Message(":usernew USER u1 u2 u3 :rn\n".to_string()),
                    recv_by_a,
                );

                let recv_by_c = _mock_sv_c._receiver.recv().unwrap();
                assert_eq!(
                    ServerResponse::Message(":usernew USER u1 u2 u3 :rn\n".to_string()),
                    recv_by_c,
                );

                assert!(client_repository_b.read().unwrap().get_client_by_nickname("usernew".to_string()).unwrap().is_valid());


    }
}