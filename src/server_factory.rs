use std::sync::{Arc, RwLock};

use crate::{client_repository::ClientRepository, server_lib::Server};

pub trait ServerFactory {
    fn create_server<T: ClientRepository + 'static>(
        &self,
        filepath: String,
        client_repository: Arc<RwLock<T>>,
    ) -> Server;
}
