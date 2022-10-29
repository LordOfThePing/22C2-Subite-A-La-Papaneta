use std::env;
use std::sync::{Arc, Mutex, RwLock};
use tp_papaneta::client_repository::{self};
use tp_papaneta::server_factory::ServerFactory;

fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let mut filepath = "/config/default_config.txt".to_string();
    let args: Vec<String> = env::args().collect();
    if !(args.is_empty()) {
        filepath = args[1].clone();
    }
    println!("{}", args[1]);
    let client_repository = client_repository::client_vector::new();
    let factory = tp_papaneta::default_server_factory::DefaultServerFactory {};
    let server = factory.create_server(filepath, Arc::new(Mutex::new(Box::new(client_repository))));
    server.run().unwrap();
    //server_run(&miServer.addresses[0]).unwrap();
    Ok(())
}
