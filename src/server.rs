use std::env;
use std::sync::{Arc, RwLock};
use tp_papaneta::server_app::repository::channel_repository::ChannelRepository;
use tp_papaneta::server_app::repository::client_repository::ClientRepository;
use tp_papaneta::server_app::repository::connection_repository::{
    connection_vector, ConnectionRepository,
};
use tp_papaneta::server_app::repository::server_repository::{server_vector, ServerRepository};
use tp_papaneta::server_app::repository::{
    channel_repository::channel_map, client_repository::client_vector,
};
use tp_papaneta::server_app::server_factory::{
    default_server_factory::DefaultServerFactory, ServerFactory,
};
fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let mut filepath = "config/config_sv.txt".to_string();
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 {
        filepath = args[1].clone();
    }
    println!("{}", filepath);
    let client_repository: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>> =
        Arc::new(RwLock::new(Box::new(client_vector::new())));

    let channel_repository: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>> =
        Arc::new(RwLock::new(Box::new(channel_map::new())));
    let connection_repository: Arc<RwLock<Box<dyn ConnectionRepository + Send + Sync>>> =
        Arc::new(RwLock::new(Box::new(connection_vector::new())));
    let server_repository: Arc<RwLock<Box<dyn ServerRepository + Send + Sync>>> =
        Arc::new(RwLock::new(Box::new(server_vector::new())));
    let factory = DefaultServerFactory {};
    let server = factory.create_server(
        filepath,
        client_repository,
        channel_repository,
        connection_repository,
        server_repository,
    );
    if let Err(err) = server.run() {
        println!("Server Halted on Error: {:?}", err);
    };
    //server_run(&miServer.addresses[0]).unwrap();
    Ok(())
}
