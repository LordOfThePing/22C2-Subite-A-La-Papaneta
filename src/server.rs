use std::env;
use tp_papaneta::server_factory::ServerFactory;
use tp_papaneta::server_lib::Server;

fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let mut filepath = "/config/default_config.txt".to_string();
    let args: Vec<String> = env::args().collect();
    if !(args.is_empty()) {
        filepath = args[1].clone();
    }
    println!("{}", args[1]);
    let server = create_server(
        tp_papaneta::default_server_factory::DefaultServerFactory {},
        filepath,
    );
    server.run().unwrap();
    //server_run(&miServer.addresses[0]).unwrap();
    Ok(())
}

fn create_server<T>(factory: T, filepath: String) -> Server
where
    T: ServerFactory,
{
    factory.create_server(filepath)
}
