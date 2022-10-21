use std::{
    io::Error,
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};

pub trait ClientHandler {
    fn handle_client(
        &self,
        stream: TcpStream,
        write_command: Sender<(i32, String)>,
        read_result: Receiver<String>,
        client_id: i32,
    ) -> Result<(), Error>;
}
