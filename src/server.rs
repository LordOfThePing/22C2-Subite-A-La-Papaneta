use std::fs::read_to_string;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::{env, thread};
use std::io::Error;
use std::sync::Arc;
use std::thread::JoinHandle;

use tp_papaneta::bnfparser::{parse, Command};
use tp_papaneta::utils::tokenizer;

struct Server {
    addresses: Vec<String>,
}

impl Server{
    fn new(filepath: String) -> Server{
        let addresses = Self::server_setup(filepath).unwrap();
        Server{
            addresses,
        }
    }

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

    fn server_run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let listener = TcpListener::bind(&self.addresses[0])?;
        //Por cada cliente que se quiere conectar al servidor, si se conecta con exito se imprime por pantalla
        //conexion establecida. Sin embargo, las procesa 1 a 1.
        let ptr_to_self = Arc::new(self);
        let mut threads:Vec<JoinHandle<_>> = vec![];
        for stream in listener.incoming() {
            let aux = ptr_to_self.clone();
            match stream {
                Ok(stream) => {
                    let handler = thread::spawn(move || {

                        //receiver failed to read from the stream
                        match aux.handle_client(stream) {
                            Ok(()) => {
                                println!("Cliente cerro la conexion exitosamente.")
                            }
                            Err(e) => {
                                println!("Cliente cerro la conexion. {:?}", e);
                            }
                        }
                    });
                    threads.push(handler);
                }
                Err(_) => {
                    println!("Fallo la conexion")
                }
            }
        }
        for handler in threads{
            handler.join().unwrap();
        }
        Ok(())
    }

    fn execute_command(&self, read: String, socket: &mut TcpStream) -> Result<(),Error>{
        match parse(read) {
            Command::Pass(_command) => {
                println!("PASS Not implemented");
                socket.write_all("PASS Not implemented\n".as_bytes())?;
            }
            Command::Nick(_command) => {
                println!("NICK Not implemented");
                socket.write_all("NICK Not implemented\n".as_bytes())?;
            }
            Command::User(_command) => {
                println!("USER Not implemented");
                socket.write_all("USER Not implemented\n".as_bytes())?;
            }
            Command::Oper(_command) => {
                println!("OPER Not implemented");
                socket.write_all("OPER Not implemented\n".as_bytes())?;
            }
            Command::Quit(_command) => {
                println!("QUIT Not implemented");
                socket.write_all("QUIT Not implemented\n".as_bytes())?;
            }
            Command::Nothing => {
                println!("No command found");

                socket.write_all("No command found\n".as_bytes())?;
            }
        }
        Ok(())
    }

    fn handle_client(&self, stream: TcpStream) -> std::io::Result<()> {
        let mut socket = stream.try_clone()?;
        let reader = BufReader::new(stream);
        let lines = reader.lines();
        // iteramos las lineas que recibimos de nuestro cliente
        for line in lines {
            let read = line?;
            println!("Recibido: {:?}", read);

           self.execute_command(read, &mut socket)?;

        }
        Ok(())
    }

}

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





