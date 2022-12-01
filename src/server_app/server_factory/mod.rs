use crate::server_app::repository::server_repository::ServerRepository;
use std::sync::{Arc, RwLock};

use super::{
    repository::{
        channel_repository::ChannelRepository, client_repository::ClientRepository,
        connection_repository::ConnectionRepository,
    },
    server_lib::Server,
};

pub mod default_server_factory;

pub trait ServerFactory {
    fn create_server(
        &self,
        filepath: String,
        client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
        channel_repository: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
        connection_repository: Arc<RwLock<Box<dyn ConnectionRepository + Send + Sync>>>,
        server_repository: Arc<RwLock<Box<dyn ServerRepository + Send + Sync>>>,
    ) -> Server;
}
