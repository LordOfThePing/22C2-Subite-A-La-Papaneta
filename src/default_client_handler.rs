use std::{
    io::{BufRead, BufReader, Error, Write},
    net::TcpStream,
    sync::mpsc::{Receiver, Sender},
};

use crate::client_handler::ClientHandler;
pub struct DefaultClientHandler {}

impl ClientHandler for DefaultClientHandler {
    fn handle_client(
        &self,
        mut stream: TcpStream,
        write_command: Sender<(i32, String)>,
        read_result: Receiver<String>,
        client_id: i32,
    ) -> Result<(), Error> {
        stream.set_nonblocking(false).unwrap();
        // iteramos las lineas que recibimos de nuestro cliente
        loop {
            let mut reader = BufReader::new(&stream);
            let mut read: String = String::new();
            reader.read_line(&mut read)?;
            // let read = line;
            read.pop();
            println!("Recibido: {:?}", read);
            // channel.send(command)
            // let command = parse(read);
            write_command.send((client_id as i32, read));
            match read_result.recv() {
                Ok(result) => stream.write_all(result.to_string().as_bytes())?,

                Err(e) => stream.write_all(format!("{:?}", e).as_bytes())?,
            }
        }
    }
}
