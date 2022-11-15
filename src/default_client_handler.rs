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

            match reader.read_line(&mut read) {
                Ok(_) => {
                    read.pop();
                }
                Err(_e) => read = "".to_string(),
            };

            //If connection was suddenly closed Client Sends empty string,
            //so this block replaces it with QUIT command.
            if read.is_empty() {
                read = "QUIT :Connection Failed".to_string();
            }

            println!("[Client: {client_id}]: {read}");

            write_command
                .send((client_id as i32, read.clone()))
                .unwrap();

            //If the command was QUIT, exit
            if read.split(' ').nth(0).unwrap() == "QUIT" {
                return Ok(());
            }
            //Otherwise the command results are read
            match read_result.recv() {
                Ok(results) => {
                    for result in results {
                        if let Err(_e) = stream.write_all(result.to_string().as_bytes()) {
                            println!("[ClientHandler] Connection Error: Cannot Send Result");
                            // write_command
                            //     .send((client_id as i32, "QUIT :Connection Failed".to_string()))
                            //     .unwrap();
                            // return Ok(());
                        }
                    }
                }
                Err(e) => {
                    println!("[ClientHandler] Server Error: {:?}", e);
                    stream.write_all(format!("Internal Erorr").as_bytes())?
                }
            }
        }
    }
}
