use std::env;
use tp_papaneta::server_lib::*;

fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let mut filepath = "/config/default_config.txt".to_string();
    let args: Vec<String> = env::args().collect();
    if !(args.is_empty()) {
        filepath = args[1].clone();
    }
    println!("{}", args[1]);
    let mi_server: Server = Server::new(filepath);
    mi_server.server_run().unwrap();
    //server_run(&miServer.addresses[0]).unwrap();
    Ok(())
}
