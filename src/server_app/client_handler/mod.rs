//! Handling of the client's message-sending and response-receiving
use crate::command_result::CommandResult;
use std::{
    io::Error,
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};

pub mod default_client_handler;

#[derive(Debug,PartialEq)]
pub enum ServerResponse {
    Message(String),
    Result(Vec<CommandResult>),
}

pub trait ClientHandler {
    fn handle_client(
        self,
        stream: TcpStream,
        write_command: Sender<(usize, String)>,
        read_result: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), Error>;
}
