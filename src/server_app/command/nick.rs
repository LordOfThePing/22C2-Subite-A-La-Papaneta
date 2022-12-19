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
pub struct Nick {
    pub prefix: Option<String>,
    pub nickname: String,
    pub hopcount: Option<u8>,
}

impl CommandType for Nick {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado
                let mut result = vec![];
                match connection.con_pass {
                    None => {
                        result.push(cr::err_nopassword());
                    }
                    Some(_) => {
                        //Fijarme si en client info no existe ya el nickname
                        let clients = client_repository.read().map_err(|err| -> BE {
                            BE::new(err, "Poisoned Connection Repository")
                        })?;
                        if clients
                            .get_active_client_by_nickname(self.nickname.clone())
                            .is_ok()
                        {
                            return Ok(vec![cr::err_nicknameinuse(self.nickname.clone())]);
                        }
                        connection.set_con_name(self.nickname.clone());
                        result.push(cr::ok());
                    }
                }
                return Ok(result);
            }
            ConnectionType::Server => {
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client = clients
                    .get_client_mut_by_nickname(self.prefix.clone().unwrap())
                    .unwrap();
                client.set_nickname(Some(self.nickname.clone()));
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

                for channel in channels.as_iter_mut() {
                    channel.update_client_name(self.prefix.clone().unwrap(), self.nickname.clone());
                }

                (
                    Ok(vec![cr::ok()]),
                    bnfgenerator::nick_msg(&self.prefix.clone().unwrap(), &self.nickname),
                )
            }
            ConnectionType::User => {
                //Ya esta logeado el usuario, quiere cambiar el nick.
                //Buscar si ya existe, si no existe guardar en login.csv y mandar
                let old_nickname = connection.con_name.clone().unwrap();
                let mut clients = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                match clients.get_client_by_nickname(self.nickname.clone()) {
                    Ok(_) => {
                        return Ok(vec![cr::err_nicknameinuse(self.nickname.clone())]);
                    }
                    Err(_) => {
                        let client = clients
                            .get_client_mut_by_nickname(connection.con_name.clone().unwrap())
                            .unwrap();
                        let result = client.change_nickname(self.nickname.clone());
                        if result.to_string() == cr::ok().to_string() {
                            connection.set_con_name(self.nickname.clone());
                        } else {
                            return Ok(vec![result]);
                        }
                    }
                }
                let mut channels = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

                for channel in channels.as_iter_mut() {
                    channel.update_client_name(old_nickname.clone(), self.nickname.clone());
                }
                (
                    Ok(vec![cr::ok()]),
                    bnfgenerator::nick_msg(&old_nickname, &self.nickname),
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

    use std::fs::File;
    use std::io::Write;
    use std::{
        fs,
        sync::{Arc, Mutex},
    };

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
    fn sets_the_nickname_correctly() {
        let client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender)),
            con_type: ConnectionType::NotLogged,
            con_name: None,
            con_pass: Some("mipass".to_string()),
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

        let mut priv_msg = bnfparser::parse("NICK santiago".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let conn_lock = connection_repository.read().unwrap();
        let client = conn_lock.get_connection_by_id(connection_id).unwrap();
        assert_eq!(client.con_name.clone().unwrap(), "santiago".to_string());
    }

    #[test]
    fn without_pass_cant_change_nick() {
        let client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender)),
            con_type: ConnectionType::NotLogged,
            con_name: None,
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

        let mut priv_msg = bnfparser::parse("NICK santiago".to_string()).unwrap();
        assert_eq!(
            priv_msg
                .set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::err_nopassword()]
        );
        let conn_lock = connection_repository.read().unwrap();
        let client = conn_lock.get_connection_by_id(connection_id).unwrap();
        assert_eq!(client.con_name.clone(), None);
    }
    #[test]
    fn nick_works_when_sent_by_servers() {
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

        let _connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: Some("pass".to_string()),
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
        let mut topic = bnfparser::parse(":user2 NICK nuevo".to_string()).unwrap();
        assert_eq!(
            topic
                .set_connection(sv2_id)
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

        let conn_lock = client_repository.read().unwrap();
        let client = conn_lock
            .get_client_by_nickname("nuevo".to_string())
            .unwrap();
        assert_eq!(client.nickname.clone().unwrap(), "nuevo".to_string());
    }

    #[test]
    fn logged_can_change_nick() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        {
            let mut file = File::create("file/test1.csv").unwrap();
            file.write_all(b"user1;NA;pass;NA;NA;USER1;\n").unwrap();
        }
        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: Some("pass".to_string()),
        });

        let client1 = ClientInfo {
            filepath: "file/test1.csv".to_string(),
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

        let mut nick = bnfparser::parse("NICK santiago".to_string()).unwrap();
        assert_eq!(
            nick.set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::ok()]
        );
        let conn_lock = connection_repository.read().unwrap();
        let client = conn_lock.get_connection_by_id(connection_id).unwrap();
        assert_eq!(client.con_name.clone().unwrap(), "santiago".to_string());

        let chan_lock = channel_repository.read().unwrap();
        let channel = chan_lock
            .get_channel_by_name("#channel1".to_string())
            .unwrap();
        assert!(channel.user_in_channel("santiago".to_string()));

        fs::remove_file("file/test1.csv").unwrap();
    }

    #[test]
    fn logged_cant_change_nick_if_its_already_in_file() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        {
            let mut file = File::create("file/test.csv").unwrap();
            file.write_all(b"user1;NA;pass;NA;NA;USER1;\n").unwrap();
            file.write_all(b"santiago;NA;pass;NA;NA;USER3;\n").unwrap();
        }
        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>) =
            std::sync::mpsc::channel();
        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: Some("user1".to_string()),
            con_pass: Some("pass".to_string()),
        });

        let client1 = ClientInfo {
            filepath: "file/test.csv".to_string(),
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

        let mut nick = bnfparser::parse("NICK santiago".to_string()).unwrap();
        assert_eq!(
            nick.set_connection(connection_id)
                .execute(
                    Arc::new(Mutex::new(server)),
                    connection_repository.clone(),
                    client_repository.clone(),
                    channel_repository.clone(),
                    server_repository
                )
                .unwrap(),
            vec![cr::err_nicknameinuse("santiago".to_string())]
        );
        let conn_lock = connection_repository.read().unwrap();
        let client = conn_lock.get_connection_by_id(connection_id).unwrap();
        assert_eq!(client.con_name.clone().unwrap(), "user1".to_string());
        let chan_lock = channel_repository.read().unwrap();
        let channel = chan_lock
            .get_channel_by_name("#channel1".to_string())
            .unwrap();
        assert!(!channel.user_in_channel("santiago".to_string()));

        fs::remove_file("file/test.csv").unwrap();
    }
}
