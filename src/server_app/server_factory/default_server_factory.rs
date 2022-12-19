//! Default implementation of the ServerFactory Trait
use std::sync::RwLock;
use std::{fs::read_to_string, sync::Arc};

use crate::server_app::repository::channel_repository::ChannelRepository;
use crate::server_app::repository::connection_repository::ConnectionRepository;
use crate::server_app::repository::server_repository::ServerRepository;
use crate::server_app::{
    repository::client_repository::ClientRepository, server_factory::ServerFactory,
    server_lib::Server, utils::tokenizer,
};
type SvSetup = (
    Vec<String>,
    usize,
    Option<String>,
    String,
    Option<String>,
    u32,
    Option<String>,
);

pub struct DefaultServerFactory {}

impl ServerFactory for DefaultServerFactory {
    ///Requirements specified in the function create_server() for Trait ServerFactory
    fn create_server(
        &self,
        file_path: String,
        client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
        channel_repository: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
        connection_repository: Arc<RwLock<Box<dyn ConnectionRepository + Send + Sync>>>,
        server_repository: Arc<RwLock<Box<dyn ServerRepository + Send + Sync>>>,
    ) -> Server {
        let (
            addresses,
            thread_pool_workers,
            sv_principal,
            servername,
            passwordsp,
            max_channels_per_user,
            name_server_principal,
        ) = Self::server_setup(file_path).unwrap();
        client_repository
            .write()
            .unwrap()
            .set_max_channels_per_user(max_channels_per_user);
        Server {
            addresses,
            clients: client_repository,
            num_of_workers: thread_pool_workers,
            channels: channel_repository,
            connections: connection_repository,
            servers_connected: server_repository,
            server_principal: sv_principal,
            name_server_principal,
            servername,
            password_to_connect: passwordsp,
        }
    }
}
impl DefaultServerFactory {
    fn server_setup(filepath: String) -> Result<SvSetup, ()> {
        let config_file_name = filepath;

        let file_content = read_to_string(config_file_name)
            .expect("Error de lectura")
            .replace('\r', "");
        let tokens = tokenizer(file_content, '\n');
        let mut token_aux;
        let mut ip = "127.0.0.1".to_string();
        let mut ports: Vec<String> = vec!["7878".to_string()];
        let mut sv_principal: Option<String> = None;
        let mut nombre_sv_principal: Option<String> = None;
        let mut servername: String = "default".to_string();
        let mut passwordsv: Option<String> = None;
        let mut workers: usize = 4; //number of thread pool workers set to 4 by default
        let mut max_channels_per_user: u32 = 10;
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
                "WORKERS" => {
                    workers = token_aux[1].clone().parse::<usize>().unwrap();
                }
                "MAX_CHANNELS_PER_USER" => {
                    max_channels_per_user = token_aux[1].clone().parse::<u32>().unwrap();
                }
                "SERVER_PRINCIPAL" => {
                    sv_principal = Some(token_aux[1].clone());
                }
                "NAME_SERVER_PRINCIPAL" => {
                    nombre_sv_principal = Some(token_aux[1].clone());
                }
                "SERVERNAME" => {
                    servername = token_aux[1].clone();
                }
                "PASSWORDSP" => {
                    passwordsv = Some(token_aux[1].clone());
                }
                &_ => {}
            }
        }
        let mut addresses: Vec<String> = vec![];
        for port in ports {
            let address = format!("{}:{}", ip, port);
            addresses.push(address);
        }

        if sv_principal.is_some() && nombre_sv_principal.is_none() {
            nombre_sv_principal = Some("PRINCIPAL".to_string())
        }
        Ok((
            addresses,
            workers,
            sv_principal,
            servername,
            passwordsv,
            max_channels_per_user,
            nombre_sv_principal,
        ))
    }
}
