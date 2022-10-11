use std::{
    io::{BufRead, BufReader, Error, Write},
    net::TcpStream,
    sync::{Arc, Mutex},
};

use crate::{bnfparser::parse, client_handler::ClientHandler, server_lib::Server};
pub struct DefaultClientHandler {}

impl ClientHandler for DefaultClientHandler {
    fn handle_client(
        &self,
        stream: TcpStream,
        server: Arc<Mutex<Server>>,
        client_id: usize,
    ) -> Result<(), Error> {
        let mut stream_cpy = stream.try_clone()?;
        let reader = BufReader::new(stream);
        let lines = reader.lines();
        // iteramos las lineas que recibimos de nuestro cliente
        for line in lines {
            let read = line?;
            println!("Recibido: {:?}", read);
            let result = parse(read)
                .set_client(client_id)
                .set_server(server.clone())
                .execute();
            stream_cpy.write_all(result.to_string().as_bytes())?;
        }

        Ok(())
    }
}
