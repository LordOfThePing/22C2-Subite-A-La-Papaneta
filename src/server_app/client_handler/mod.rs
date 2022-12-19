//! Handling of the client's message-sending and response-receiving
use crate::command_result::CommandResult;
use std::{
    io::{Error, Read, Write},
    sync::mpsc::{Receiver, Sender},
};

pub mod default_client_handler;

#[derive(Debug, PartialEq, Eq)]
pub enum ServerResponse {
    Message(String),
    Result(Vec<CommandResult>),
}

pub trait ClientHandler {
    fn handle_client<R, W>(
        self,
        stream_in: R,
        stream_out: W,
        write_command: Sender<(usize, String)>,
        read_result: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), Error>
    where
        R: Read + Send + Sync + 'static,
        W: Write + Send + Sync + 'static;
}
