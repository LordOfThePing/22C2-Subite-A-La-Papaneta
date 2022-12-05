use std::{
    io::{BufRead, BufReader, Error, Write, Read},
    sync::{
        mpsc::{Receiver, Sender},
        Arc,
    },
    thread,
};

use crate::server_app::biblical_error::BiblicalError;

use super::{ClientHandler, ServerResponse};

pub struct DefaultClientHandler {}

impl ClientHandler for DefaultClientHandler {
    fn handle_client <R, W>(
        self,
        stream_in: R,
        stream_out: W,
        send_to_server: Sender<(usize, String)>,
        read_from_server: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), Error> where R: Read + Send + Sync + 'static, W: Write + Send + Sync + 'static
        {
        let arc_self = Arc::new(self);
        let arc_self_aux = Arc::clone(&arc_self);

        let listen = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self_aux
                .client_to_server(stream_in, send_to_server, client_id)
                
        });

        let respond = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self
                .server_to_client(stream_out, read_from_server, client_id)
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
    fn client_to_server<R: Read>(
        &self,
        stream_in: R,
        send_to_server: Sender<(usize, String)>,
        client_id: usize,
    ) -> Result<(), BiblicalError> {
        let mut reader = BufReader::new(stream_in);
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

    fn server_to_client<W: Write>(
        &self,
        mut stream_out: W,
        read_from_server: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), BiblicalError> {
        //Otherwise the command results are read
        loop {
            match read_from_server.recv() {
                Err(e) => {
                    println!("[OUT {client_id}] Server Error: {:?}", e);
                    stream_out.write_all("Internal Error".to_string().as_bytes())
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
                                stream_out.write_all(result.to_string().as_bytes())
                                    .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error writing on TcpStream (2)")})?;
                                
                            }
                        }
                        ServerResponse::Message(message) => {
                            //Debug
                            println!("[OUT {client_id} (MSG)]: {:?}", message);
                            stream_out.write_all(message.as_bytes())
                                .map_err(|err| -> BiblicalError{BiblicalError::new(err, "Error writing MSGon TcpStream (3)")})?;
                        }
                    }
                }
            }
        }
    }
}
