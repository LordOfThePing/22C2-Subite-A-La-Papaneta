use std::{
    io::{BufRead, BufReader, Error, Write},
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};

use crate::client_handler::ClientHandler;
use crate::command::command_result::CommandResult;

pub struct DefaultClientHandler {}

impl ClientHandler for DefaultClientHandler {
    fn handle_client(
        &self,
        mut stream: TcpStream,
        write_command: Sender<(i32, String)>,
        read_result: Receiver<Vec<CommandResult>>,
        client_id: i32,
    ) -> Result<(), Error> {
        // iteramos las lineas que recibimos de nuestro cliente
        loop {
            let mut reader = BufReader::new(&stream);
            let mut read: String = String::new();
            
            if let Err(e) = reader.read_line(&mut read) {
                let reason = "QUIT :Connection failed".to_string();
                write_command.send((client_id as i32, reason)).unwrap();
                return Ok(());
            }
            // let read = line;
            read.pop();
            println!("Recibido: {:?}", read);
            // channel.send(command)
            // let command = parse(read);
            write_command.send((client_id as i32, read)).unwrap();
            match read_result.recv() {
                Ok(results) => {
                    for result in results {
                        if result.is_quit() {
                            return Ok(());
                        }
                        stream.write_all(result.to_string().as_bytes())?;
                    }
                }

                Err(e) => stream.write_all(format!("{:?}", e).as_bytes())?,
            }
        }
    }
}
