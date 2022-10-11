use crate::server_lib::Server;
use std::{
    io::Error,
    net::TcpStream,
    sync::{Arc, Mutex},
};

pub trait ClientHandler {
    fn handle_client(
        &self,
        stream: TcpStream,
        server: Arc<Mutex<Server>>,
        client_id: usize,
    ) -> Result<(), Error>;
}
