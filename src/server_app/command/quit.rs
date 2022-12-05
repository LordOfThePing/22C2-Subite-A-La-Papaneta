use super::CommandType;
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::repository::client_repository;
use crate::server_app::server_lib::{SharedChannelRepo, SharedConnectionRepo, SharedServerRepo};
use crate::server_app::utils::bnfgenerator;
use crate::{
    command_result::{CommandResult, self as cr},
    server_app::server_lib::{Server, SharedClientRepo},
};
use std::{
    any::Any,
    sync::{Arc, Mutex}, 
};

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    pub prefix: Option<String>,
    pub quit_message: Option<String>,
}

impl CommandType for Quit {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        
        let connection = connections.get_connection_by_id(connection_id)?.clone();
        drop(connections);

        let (result, broadcast_msgs) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un away.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                match (self.prefix.clone(), self.quit_message.clone()){
                    //If server is telling us to QUIT user (prefix)
                    (Some(nickname), Some(quit_message)) => {
                        let mut sv = server
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                        let result = sv.quit_user(nickname, quit_message.clone())?;
                        let broadcast_msgs = vec![bnfgenerator::quit_msg(&self.prefix.clone().unwrap(), &quit_message)];
                        
                        (Ok(vec![result]), broadcast_msgs)
                    }
                    //If message comes from server who failed (Client Handler sends QUIT :Connection Failed) on failure
                    //In this case there would be no prefix and we can assume the server has disconnected
                    (None, _) => {
                        let quitting_server = connection.con_name.clone().unwrap();
                        let mut conn_r_lock = connection_repository.write()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Connectoin Repository") })?;

                        conn_r_lock.remove_by_id(connection_id)?;
                        drop(conn_r_lock);

                        let client_r_lock = client_repository.read()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                        //All clients accessed via quitting server
                        let quitting_nicknames = 
                            client_r_lock.as_iter()
                                .filter(|client| client.adyacent_servername == Some(quitting_server.clone()))
                                .map(|client| client.get_nickname().unwrap());
                                          
                        let broadcast_msgs: Vec<String> = quitting_nicknames.map(|nick|
                            bnfgenerator::quit_msg(&nick, "Server Quitted")
                        ).collect();
                        
                        (Ok(vec![]), broadcast_msgs)
                    }
                    _ => return Ok(vec![cr::err_needmoreparams("QUIT".to_string())])
                }
            }
            ConnectionType::User => {
                let nickname = connection.con_name.clone().unwrap();
                let msg = match &self.quit_message {
                    Some(m) => m.clone(),
                    None => nickname.clone(),
                };
                
                let mut sv = server
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                
                let result = sv.quit_user(nickname.clone(), msg)?;
                let quit_message = match &self.quit_message {
                    Some(msg) => msg.clone(),
                    None => "".to_string(),
                };

                let mut connection_r_lock = connection_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
            
                connection_r_lock.remove_by_name(nickname)?;
                drop(connection_r_lock);
                
                let broadcast_msgs = vec![bnfgenerator::quit_msg(&connection.con_name.clone().unwrap(), &quit_message)];
                (Ok(vec![result]),broadcast_msgs)
            }
        };

        //Broadcast to other servers
        let server_r_lock = server_repository
        .read()
        .map_err(|err| -> BE{BE::new(err, "Poisoned Server Repository")})?;
        
        for server in server_r_lock.as_iter(){
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && matches!(connection.con_type, ConnectionType::Server){
                continue;
            }
            let sender = server.sender_client.lock()
                .map_err(|err| -> BE{BE::new(err, "Poisoned Server Sender")})?;
            for broadcast_msg in &broadcast_msgs{
                sender.send(ServerResponse::Message(broadcast_msg.clone())).map_err(|err| -> BE{ BE::new(err, "Couldn't send to server via channel")})?;
            }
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
mod test{
    use std::sync::{mpsc::{Receiver, Sender}, Arc, Mutex, RwLock};

    use crate::server_app::{server_lib::{Server, SharedClientRepo, SharedChannelRepo, SharedServerRepo, SharedConnectionRepo}, client_handler::ServerResponse, repository::{client_repository::ClientRepository, server_repository::ServerRepository, connection_repository::ConnectionRepository}, client_info::ClientInfo, connection_info::{ConnectionType, ConnectionInfo}, server_info::ServerInfo, utils::{bnfgenerator, bnfparser}};
/*                    
                                serverD
                                /  4
serverA --- serverB --- serverC 
    1           |           3   \
                2              serverE
                                   5
*/
    struct MockServer{
        name: String,
        receiver: Receiver<ServerResponse>,
        con_id: usize,
    }
    struct MockClient{
        client_info: ClientInfo,
        receiver: Receiver<ServerResponse>,
        con_id: usize,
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
    client_repository_b.add_client(client1.clone());
             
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
         sender_client: sc2_send.clone(), 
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
    client_repository_b.add_client(client3.clone());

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
    client_repository_b.add_client(client4.clone());
    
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
    client_repository_b.add_client(client5.clone());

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
        name: "serverA".to_string(),
        receiver: ba_recv,
        con_id: connection_a_id,
    };
    let mock_sv_c = MockServer{
        name: "serverC".to_string(),
        receiver: bc_recv,
        con_id: connection_c_id,
    };

    let mock_c2 = MockClient{
        client_info: client2,
        receiver: sc2_recv,
        con_id: connection_id_client2,
    };

    (server_b, mock_sv_a, mock_sv_c, mock_c2,
        client_repository_b.clone(), channel_repository_b.clone(),
        server_repository_b.clone(), connection_repository_b.clone())

   }

   #[test]
    fn quit_works_if_sent_by_user(){
        let (mut server_b, mut mock_sv_a, mut mock_sv_c, 
            mut mock_c2, mut client_r, mut channel_r, 
            mut server_r, mut conn_r) = init();
        
        assert!(&client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);

        let mut quit_msg = bnfparser::parse("QUIT :playing badmington".to_string()).unwrap();
        quit_msg.set_connection(mock_c2.con_id).execute(server_b,
            conn_r, client_r.clone(), channel_r, server_r).unwrap();
        
        assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);

    }

    #[test]
    fn quit_works_if_sent_by_sv(){
        let (mut server_b, mut mock_sv_a, mut mock_sv_c, 
            mut mock_c2, mut client_r, mut channel_r, 
            mut server_r, mut conn_r) = init();
        
        assert!(&client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);

        let mut quit_msg = bnfparser::parse(":user2 QUIT :playing badmington".to_string()).unwrap();
        quit_msg.set_connection(mock_sv_c.con_id).execute(server_b,
            conn_r.clone(), client_r.clone(), channel_r, server_r).unwrap();
        
        assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);
    }
    
    #[test]
    fn quit_works_if_sent_by_failing_sv(){
        let (mut server_b, mut mock_sv_a, mut mock_sv_c, 
            mut mock_c2, mut client_r, mut channel_r, 
            mut server_r, mut conn_r) = init();
        
        assert!(&conn_r.read().unwrap().get_connection_by_id(mock_sv_c.con_id).is_ok());
        
        let mut quit_msg = bnfparser::parse("QUIT :Connection Error".to_string()).unwrap();
        quit_msg.set_connection(mock_sv_c.con_id).execute(server_b,
            conn_r.clone(), client_r, channel_r, server_r).unwrap();
            
        assert!(conn_r.read().unwrap().get_connection_by_id(mock_sv_c.con_id).is_err());
    }

    #[test]
    fn quit_broadcasts_message(){
        let (mut server_b, mut mock_sv_a, mut mock_sv_c, 
            mut mock_c2, mut client_r, mut channel_r, 
            mut server_r, mut conn_r) = init();
        
        assert!(&client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);

        let mut quit_msg = bnfparser::parse(":user2 QUIT :playing badmington".to_string()).unwrap();
        quit_msg.set_connection(mock_sv_c.con_id).execute(server_b,
            conn_r, client_r.clone(), channel_r, server_r).unwrap();
        
        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message(":user2 QUIT :playing badmington\n".to_string())
        );
        let recv_by_c = mock_sv_c.receiver.recv().unwrap();
        assert_eq!(
            recv_by_c,
            ServerResponse::Message(":user2 QUIT :playing badmington\n".to_string())
        );
        
        
        assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().active);

    }
}
