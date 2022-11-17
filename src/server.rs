use std::env;
use std::sync::{Arc, RwLock};
use tp_papaneta::server_app::server_factory::{ServerFactory, default_server_factory::DefaultServerFactory};
use tp_papaneta::server_app::repository::client_repository::client_vector;
fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let mut filepath = "config/config_sv.txt".to_string();
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 {
        filepath = args[1].clone();
    }
    println!("{}", filepath);
    let client_repository = client_vector::new();
    let factory = DefaultServerFactory {};
    let server = factory.create_server(filepath, Arc::new(RwLock::new(Box::new(client_repository))));
    server.run().unwrap();
    //server_run(&miServer.addresses[0]).unwrap();
    Ok(())
}
