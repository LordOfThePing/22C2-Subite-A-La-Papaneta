use std::sync::{Arc, RwLock};

use super::{
    repository::{channel_repository::ChannelRepository, client_repository::ClientRepository},
    server_lib::Server,
};

pub mod default_server_factory;

pub trait ServerFactory {
    fn create_server(
        &self,
        filepath: String,
        client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
        channel_repository: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
    ) -> Server;
}
