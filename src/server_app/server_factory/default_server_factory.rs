use std::sync::{RwLock};
use std::{fs::read_to_string, sync::Arc};

use crate::server_app::repository::channel_repository::ChannelRepository;
use crate::server_app::{
    repository::client_repository::ClientRepository, server_factory::ServerFactory, server_lib::Server,
    utils::tokenizer,
};

pub struct DefaultServerFactory {}

impl ServerFactory for DefaultServerFactory {
    fn create_server(
        &self,
        file_path: String,
        client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
        channel_repository: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
    ) -> Server {
        let addresses = Self::server_setup(file_path).unwrap();

        Server {
            addresses,
            clients: client_repository,
            num_of_workers: 10_i32,
            channels: channel_repository,
        }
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
