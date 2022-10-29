use std::sync::{Arc, Mutex, RwLock};

use crate::{client_repository::ClientRepository, server_lib::Server};

pub trait ServerFactory {
    fn create_server(
        &self,
        filepath: String,
        client_repository: Arc<Mutex<Box<dyn ClientRepository + Send + Sync + 'static>>>,
    ) -> Server;
}
