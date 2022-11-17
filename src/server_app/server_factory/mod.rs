use std::sync::{Arc, RwLock};

use super::{repository::client_repository::ClientRepository, server_lib::Server};

pub mod default_server_factory;

pub trait ServerFactory {
    fn create_server(
        &self,
        filepath: String,
        client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
    ) -> Server;
}
