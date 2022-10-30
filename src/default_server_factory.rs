use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Mutex};
use std::{
    fs::read_to_string,
    sync::{Arc, RwLock},
};

use crate::{
    client_repository::ClientRepository, server_factory::ServerFactory, server_lib::Server,
    utils::tokenizer,
};

pub struct DefaultServerFactory {}

impl ServerFactory for DefaultServerFactory {
    fn create_server(
        &self,
        file_path: String,
        client_repository: Arc<Mutex<Box<dyn ClientRepository + Send + Sync + 'static>>>,
    ) -> Server {
        let addresses = Self::server_setup(file_path).unwrap();

        Server {
            addresses,
            clients: client_repository,
            num_of_workers: 10_i32,
            channels: Vec::new(),
        }

        //Channels with Workers
        // let mut channel_pairs: Vec<(Sender<String>, Receiver<(i32, String)>)> = vec![];
        // let mut sv_mutex = Arc::new(Mutex::new(self));
        // let mut workers = vec![];

        // for _i in 0..new_server.num_of_workers {
        //     let (w_tx, w_rx): (Sender<(i32, String)>, Receiver<(i32, String)>) =
        //         mpsc::channel();
        //     let (w_tx2, w_rx2): (Sender<String>, Receiver<String>) = mpsc::channel();
        //     channel_pairs.push((w_tx2,w_rx));
        //     let worker = thread::spawn(move || {
        //         loop{
        //             match w_rx.recv(){
        //                 Ok((client_id,cmd)) => {
        //                     match bnfparser::parse(cmd).set_client(client_id as usize).execute(sv_mutex){
        //                         Success(t) => ,
        //                         Error(t) => ,
        //                     }
        //                 },
        //                 Err(_) => {},
        //             }

        //         }
        //     });
        //     workers.push(worker);
        // }
    }
}

impl DefaultServerFactory {
    fn server_setup(filepath: String) -> std::io::Result<Vec<String>> {
        let config_file_name = filepath;

        let file_content = read_to_string(config_file_name)
            .expect("Error de lectura")
            .replace('\r', "");
        let tokens = tokenizer(file_content, '\n');
        let mut token_aux;
        let mut ip = "127.0.0.1".to_string();
        let mut ports: Vec<String> = vec!["7878".to_string()];
        for token in tokens {
            token_aux = tokenizer(token, '=');
            let key = token_aux[0].as_str();
            match key {
                "IP" => {
                    ip = token_aux[1].clone();
                }
                "PORTS" => {
                    let ports_aux = token_aux[1].clone();
                    ports = tokenizer(ports_aux, ',');
                }
                &_ => {}
            }
        }
        let mut addresses: Vec<String> = vec![];
        for port in ports {
            let address = format!("{}:{}", ip, port);
            addresses.push(address);
        }
        Ok(addresses)
    }
}
