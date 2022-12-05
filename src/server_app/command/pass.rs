use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    pub password: String,
}

impl CommandType for Pass {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        match connection.con_type {
            ConnectionType::NotLogged => {
                connection.set_password(self.password.clone());
                Ok(vec![cr::ok()])
            }
            _ => Ok(vec![cr::err_alreadyregistred()]),
        }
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

    use std::{
        sync::{Arc, Mutex},
    };

    use crate::server_app::client_handler::ServerResponse;

    use crate::server_app::repository::channel_repository::ChannelRepository;
    use crate::server_app::repository::client_repository::ClientRepository;
    use crate::server_app::repository::connection_repository::ConnectionRepository;
    use std::sync::mpsc::{Receiver, Sender};
    use crate::server_app::connection_info::ConnectionInfo;
    use std::sync::RwLock;
    use crate::server_app::utils::bnfparser;


    use crate::server_app::channel::Channel;
    use crate::server_app::client_info::ClientInfo;
    use crate::server_app::repository::server_repository::ServerRepository;
    use crate::server_app::server_info::ServerInfo;

    #[test]
    fn sets_the_password_correctly() {
        let mut client_repository = crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository = crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository = crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>)
            = std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::NotLogged,
            con_name: None,
            con_pass: None,
        });


        let client_repository: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository)));
        let channel_repository: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository)));
        let connection_repository: SharedConnectionRepo = Arc::new(RwLock::new(Box::new(connection_repository)));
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

        let mut priv_msg = bnfparser::parse("PASS micontra".to_string()).unwrap();
        assert_eq!(
            priv_msg.set_connection(connection_id)
                .execute(Arc::new(Mutex::new(server)),
                         connection_repository.clone(),
                         client_repository.clone(),
                         channel_repository.clone(),
                         server_repository).unwrap(),
            vec![cr::ok()]
        );
        let conn_lock = connection_repository.read().unwrap();
        let client = conn_lock.get_connection_by_id(connection_id).unwrap();
        assert_eq!(
            client.con_pass.clone().unwrap(),
            "micontra".to_string()
        );
    }

    #[test]
    fn cant_change_password_if_logged() {
        let mut client_repository = crate::server_app::repository::client_repository::client_vector::new();
        let channel_repository = crate::server_app::repository::channel_repository::channel_map::new();
        let mut connection_repository = crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let (sc_sender, _sc_receiver): (Sender<ServerResponse>, Receiver<ServerResponse>)
            = std::sync::mpsc::channel();

        let connection_id = connection_repository.add_connection(ConnectionInfo {
            sender_client: Arc::new(Mutex::new(sc_sender.clone())),
            con_type: ConnectionType::User,
            con_name: None,
            con_pass: None,
        });


        let client_repository: SharedClientRepo = Arc::new(RwLock::new(Box::new(client_repository)));
        let channel_repository: SharedChannelRepo = Arc::new(RwLock::new(Box::new(channel_repository)));
        let connection_repository: SharedConnectionRepo = Arc::new(RwLock::new(Box::new(connection_repository)));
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

        let mut priv_msg = bnfparser::parse("PASS micontra".to_string()).unwrap();
        assert_eq!(
            priv_msg.set_connection(connection_id)
                .execute(Arc::new(Mutex::new(server)),
                         connection_repository,
                         client_repository.clone(),
                         channel_repository.clone(),
                         server_repository).unwrap(),
            vec![cr::err_alreadyregistred()]
        );
    }
}