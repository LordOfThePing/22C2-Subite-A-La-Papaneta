use std::{
    io::{BufRead, BufReader, Error, Write},
    net::TcpStream,
    sync::{
        mpsc::{Receiver, Sender},
        Arc,
    },
    thread, time::Duration,
};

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

        let listen = thread::spawn(move || {
            arc_self_aux
                .client_to_server(stream_clone, send_to_server, client_id)
                .unwrap();
        });

        let respond = thread::spawn(move || {
            arc_self
                .server_to_client(stream, read_from_server, client_id)
                .unwrap();
        });

        listen.join().unwrap();
        respond.join().unwrap();

        Ok(())
    }
}

impl DefaultClientHandler {
    fn client_to_server(
        &self,
        stream: TcpStream,
        send_to_server: Sender<(usize, String)>,
        client_id: usize,
    ) -> Result<(), ()> {
        let mut reader = BufReader::new(&stream);
        let mut read: String;
        loop {
            println!("Readin'");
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
            //println!("[IN: {client_id}]: {read}");
            send_to_server
                .send((client_id as usize, read.clone()))
                .unwrap();

            //If the command was QUIT, exit
            if read.split(' ').next().unwrap() == "QUIT" {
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
    ) -> Result<(), ()> {
        //Otherwise the command results are read
        loop {
            match read_from_server.recv() {
                Err(e) => {
                    println!("[OUT {client_id}] Server Error: {:?}", e);
                    stream
                        .write_all("Internal Error".to_string().as_bytes())
                        .unwrap();
                }

                Ok(received) => {
                    match received {
                        ServerResponse::Result(results) => {
                            for result in results {
                                //Debug
                                //println!("[OUT {client_id}]: {:?}", result);
                                if result.is_quit() {
                                    //println!("[ServerToClient {client_id}] «Quitting»");
                                    return Ok(());
                                }
                                if let Err(_e) = stream.write_all(result.to_string().as_bytes()) {
                                    
                                    println!("[OUT {client_id}] Connection Error: Cannot Send Result");
                                }
                            }
                        }
                        ServerResponse::Message(message) => {
                            //Debug
                            //println!("[OUT {client_id} (MSG)]: {:?}", message);
                            stream.write_all(message.as_bytes()).unwrap();
                        }
                    }
                }
            }
        }
    }
}
