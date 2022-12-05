//! By default the handling of the client is done concurrently by two threads.
//! One thread handles the input of a client and sends it through the pipe that leads to the server said client is connected to,
//! and the other interprets the response send by the server as a consequence of a command request.
use std::{
    io::{BufRead, BufReader, Error, Write},
    net::TcpStream,
    sync::{
        mpsc::{Receiver, Sender, SendError},
        Arc,
    },
    thread,
};

use crate::server_app::biblical_error::BiblicalError;

use super::{ClientHandler, ServerResponse};

pub struct DefaultClientHandler {}

impl ClientHandler for DefaultClientHandler {
    fn handle_client(
        self,
        stream: TcpStream,
        send_to_server: Sender<(usize, String)>,
        read_from_server: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), Error> {
        let arc_self = Arc::new(self);
        let stream_clone = stream.try_clone().unwrap();
        let arc_self_aux = Arc::clone(&arc_self);

        let listen = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self_aux
                .client_to_server(stream_clone, send_to_server, client_id)
                
        });

        let respond = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self
                .server_to_client(stream, read_from_server, client_id)
        });

        match listen.join(){
            Ok(_) => {},
            Err(err) => println!("{:?}", err),
        }

        match respond.join(){
            Ok(_) => {},
            Err(err) => println!("{:?}", err),
        }
        Ok(())
    }
}

impl DefaultClientHandler {
    fn client_to_server(
        &self,
        stream: TcpStream,
        send_to_server: Sender<(usize, String)>,
        client_id: usize,
    ) -> Result<(), BiblicalError> {
        let mut reader = BufReader::new(&stream);
        let mut read: String;
        loop {
            read = String::new();
            match reader.read_line(&mut read) {
                Ok(_) => {
                    read.pop();
                }
                Err(_e) => {
                    read = "".to_string()},
            };

            //If connection was suddenly closed Client Sends empty string,
            //so this block replaces it with QUIT command.
            if read.is_empty() {
                read = "QUIT :Connection Failed".to_string();
            }
            //Debug
            println!("[IN: {client_id}]: {read}");
            send_to_server
                .send((client_id as usize, read.clone()))
                .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error sending through channel")})?;

            //If the command was QUIT, exit
            if read.split(' ').next() == Some("QUIT"){
                //println!("[ClientToServer {client_id}] «Quitting»");
                return Ok(());
            }

        }
    }

    fn server_to_client(
        &self,
        mut stream: TcpStream,
        read_from_server: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), BiblicalError> {
        //Otherwise the command results are read
        loop {
            match read_from_server.recv() {
                Err(e) => {
                    println!("[OUT {client_id}] Server Error: {:?}", e);
                    stream.write_all("Internal Error".to_string().as_bytes())
                        .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error writing on TcpStream (1)")})?;
                }

                Ok(received) => {
                    match received {
                        ServerResponse::Result(results) => {
                            for result in results {
                                //Debug
                                println!("[OUT {client_id}]: {:?}", result);
                                if result.is_quit() {
                                    //println!("[ServerToClient {client_id}] «Quitting»");
                                    return Ok(());
                                }
                                stream.write_all(result.to_string().as_bytes())
                                    .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error writing on TcpStream (2)")})?;
                                
                            }
                        }
                        ServerResponse::Message(message) => {
                            //Debug
                            println!("[OUT {client_id} (MSG)]: {:?}", message);
                            stream.write_all(message.as_bytes())
                                .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error writing MSGon TcpStream (3)")})?;
                        }
                    }
                }
            }
        }
    }
}
