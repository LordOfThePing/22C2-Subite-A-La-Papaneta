use crate::command_result::CommandResult;
use std::{
    io::Error,
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};

pub mod default_client_handler;

pub enum ServerResponse{
    Message(String),
    Result(Vec<CommandResult>),
}

pub trait ClientHandler {
    fn handle_client(
        self,
        stream: TcpStream,
        write_command: Sender<(i32, String)>,
        read_result: Receiver<ServerResponse>,
        client_id: i32,
    ) -> Result<(), Error>;
}
