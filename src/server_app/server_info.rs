//! Structure to support server interconnection via server_repositories
use crate::server_app::client_handler::ServerResponse;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub sender_client: Arc<Mutex<Sender<ServerResponse>>>,
    pub server_name: String,
    pub adyacent_server_name: String,
}

impl ServerInfo {
    pub fn new(
        sender_client: Arc<Mutex<Sender<ServerResponse>>>,
        server_name: String,
        adyacent_server_name: String,
        server_pass: String,
    ) -> Option<ServerInfo> {
        let filepath = "file/servers.csv".to_string();
        let file = File::open(filepath).unwrap();
        let reader = BufReader::new(file);
        for line in reader.lines() {
            let aux: String = line.unwrap();
            println!("{:?}", &aux);
            match aux.find(';') {
                Some(indice) => {
                    let name = &aux.as_str()[..indice];
                    let pass = &aux.as_str()[indice + 1..];
                    if *name == server_name && *pass == server_pass {
                        return Some(ServerInfo {
                            sender_client,
                            server_name,
                            adyacent_server_name,
                        });
                    }
                }
                None => {
                    return None;
                }
            }
        }
        None
    }
}
