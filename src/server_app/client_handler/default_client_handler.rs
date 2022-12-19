//! By default the handling of the client is done concurrently by two threads.
//! One thread handles the input of a client and sends it through the pipe that leads to the server said client is connected to,
//! and the other interprets the response send by the server as a consequence of a command request.
use std::{
    io::{BufRead, BufReader, Error, Read, Write},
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
    fn handle_client<R, W>(
        self,
        stream_in: R,
        stream_out: W,
        send_to_server: Sender<(usize, String)>,
        read_from_server: Receiver<ServerResponse>,
        client_id: usize,
    ) -> Result<(), Error>
    where
        R: Read + Send + Sync + 'static,
        W: Write + Send + Sync + 'static,
    {
        let arc_self = Arc::new(self);
        let arc_self_aux = Arc::clone(&arc_self);

        let listen = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self_aux.client_to_server(stream_in, send_to_server, client_id)
        });

        let respond = thread::spawn(move || -> Result<(), BiblicalError> {
            arc_self.server_to_client(stream_out, read_from_server, client_id)
        });

        match listen.join() {
            Ok(_) => {}
            Err(err) => println!("{:?}", err),
        }

        match respond.join() {
            Ok(_) => {}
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
        loop {
            let mut read = String::new();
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
            //Debug
            println!("[IN: {client_id}]: {read}");
            send_to_server
                .send((client_id as usize, read.clone()))
                .map_err(|err| -> BiblicalError {
                    BiblicalError::new(err, "Error sending through channel")
                })?;

            //If the command was QUIT, exit
            if read.split(' ').next() == Some("QUIT") {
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
                    stream_out
                        .write_all("Internal Error".to_string().as_bytes())
                        .map_err(|err| -> BiblicalError {
                            BiblicalError::new(err, "Error writing on TcpStream (1)")
                        })?;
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
                                stream_out
                                    .write_all(result.to_string().as_bytes())
                                    .map_err(|err| -> BiblicalError {
                                        BiblicalError::new(err, "Error writing on TcpStream (2)")
                                    })?;
                            }
                        }
                        ServerResponse::Message(message) => {
                            //Debug
                            println!("[OUT {client_id} (MSG)]: {:?}", message);
                            stream_out.write_all(message.as_bytes()).map_err(
                                |err| -> BiblicalError {
                                    BiblicalError::new(err, "Error writing MSGon TcpStream (3)")
                                },
                            )?;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod test {

    struct StreamInMock {
        messages: Vec<String>,
    }
    impl Read for StreamInMock {
        fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> std::io::Result<usize> {
            let message = self.messages.pop().unwrap();
            //println!("Read {:?}", message);
            //println!(" Bytes {:?}", message.as_bytes());
            let cursor = Cursor::new(message);
            let mut reader = BufReader::new(cursor);
            reader.read(buf)
            // println!("buf: {:?}", buf);
        }
    }

    struct StreamOutMock {
        sender: Arc<Mutex<Sender<String>>>,
    }
    impl Write for StreamOutMock {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let vec: Vec<u8> = buf.to_owned();
            let len = vec.len();
            println!("Wrote: {:?}", String::from_utf8(vec.clone()).unwrap());
            self.sender
                .lock()
                .unwrap()
                .send(String::from_utf8(vec).unwrap())
                .unwrap();
            Ok(len)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            println!("Flush");
            Ok(())
        }
    }
    use crate::command_result as cr;
    use crate::server_app::client_handler::{ClientHandler, ServerResponse};
    use std::{
        io::{BufReader, Cursor, Read, Write},
        sync::{
            mpsc::{channel, Receiver, Sender},
            Arc, Mutex,
        },
        thread,
    };

    use super::DefaultClientHandler;

    #[test]
    fn handler_passes_msgs_toserver_and_halts_on_empty_msg() {
        let handler = DefaultClientHandler {};

        let stream_in = StreamInMock {
            messages: vec![
                "\n".to_string(),
                "NICK juan\n".to_string(),
                "PASS juan\n".to_string(),
            ],
        };

        let (stream_out_redirect_send, _stream_out_redirect_recv): (
            Sender<String>,
            Receiver<String>,
        ) = channel();

        let stream_out = StreamOutMock {
            sender: Arc::new(Mutex::new(stream_out_redirect_send)),
        };

        //Server to ClientHandler
        let (sc_send, sc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = channel();

        //Mock server responses for Handler
        sc_send
            .send(ServerResponse::Result(vec![cr::ok()]))
            .unwrap();
        sc_send
            .send(ServerResponse::Result(vec![cr::ok()]))
            .unwrap();
        sc_send
            .send(ServerResponse::Result(vec![cr::end_connection()]))
            .unwrap();

        //ClientHandler to Server
        type HandlerToServerChan = (Sender<(usize, String)>, Receiver<(usize, String)>);
        let (cs_send, cs_recv): HandlerToServerChan = channel();

        let thread = thread::spawn(|| {
            handler
                .handle_client(stream_in, stream_out, cs_send, sc_recv, 99)
                .unwrap();
        });

        let received_by_sv = cs_recv.recv().unwrap();
        assert_eq!(received_by_sv, (99, "PASS juan".to_string()));

        let received_by_sv = cs_recv.recv().unwrap();
        assert_eq!(received_by_sv, (99, "NICK juan".to_string()));

        let received_by_sv = cs_recv.recv().unwrap();
        assert_eq!(received_by_sv, (99, "QUIT :Connection Failed".to_string()));

        let join = thread.join();
        assert!(matches!(join, Ok(_)));
    }

    #[test]
    fn handler_passes_server_reponse_to_client() {
        let handler = DefaultClientHandler {};

        let stream_in = StreamInMock {
            messages: vec![
                "\n".to_string(),
                "KICK &no-chan peter\n".to_string(),
                "PASS juan\n".to_string(),
            ],
        };

        let (stream_out_redirect_send, stream_out_redirect_recv): (
            Sender<String>,
            Receiver<String>,
        ) = channel();

        let stream_out = StreamOutMock {
            sender: Arc::new(Mutex::new(stream_out_redirect_send)),
        };

        //Server to ClientHandler
        let (sc_send, sc_recv): (Sender<ServerResponse>, Receiver<ServerResponse>) = channel();

        //Mock server responses for Handler
        sc_send
            .send(ServerResponse::Result(vec![cr::ok()]))
            .unwrap();
        sc_send
            .send(ServerResponse::Result(vec![cr::err_nosuchchannel(
                "#no-chan".to_string(),
            )]))
            .unwrap();
        sc_send
            .send(ServerResponse::Result(vec![cr::end_connection()]))
            .unwrap();

        //ClientHandler to Server
        type HandlerToServerChan = (Sender<(usize, String)>, Receiver<(usize, String)>);
        let (cs_send, _cs_recv): HandlerToServerChan = channel();

        let thread = thread::spawn(|| {
            handler
                .handle_client(stream_in, stream_out, cs_send, sc_recv, 99)
                .unwrap();
        });

        //Recv by client
        let received = stream_out_redirect_recv.recv().unwrap();
        assert_eq!(received, cr::ok().to_string());

        let received = stream_out_redirect_recv.recv().unwrap();
        assert_eq!(
            received,
            cr::err_nosuchchannel("#no-chan".to_string()).to_string()
        );

        let join = thread.join();
        assert!(matches!(join, Ok(_)));
    }
}
