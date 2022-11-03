use std::{
    io::Error,
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};
use crate::command::command_result::CommandResult;

pub trait ClientHandler {
    fn handle_client(
        &self,
        stream: TcpStream,
        write_command: Sender<(i32, String)>,
        read_result: Receiver<Vec<CommandResult>>,
        client_id: i32,
    ) -> Result<(), Error>;
}
