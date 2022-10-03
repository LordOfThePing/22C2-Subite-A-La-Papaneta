
use std::fs::read_to_string;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::{env, thread};

use tp_papaneta::bnfparser::{parse, Command};
use tp_papaneta::utils::tokenizer;

fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    //let address = "127.0.0.1:7878";
    let addresses = server_setup().unwrap();
    server_run(&addresses[0]).unwrap();
    Ok(())
}

fn server_setup() -> std::io::Result<Vec<String>> {
    let args: Vec<String> = env::args().collect();
    if args.is_empty() {
        return Ok(vec!["127.0.0.1:7878".to_string()]);
    }
    println!("{}", args[1]);
    let config_file_name = &args[1];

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

fn server_run(address: &str) -> std::io::Result<()> {
    //Crea el server en la adress pasada por parametro
    let listener = TcpListener::bind(address)?;
    //Por cada cliente que se quiere conectar al servidor, si se conecta con exito se imprime por pantalla
    //conexion establecida. Sin embargo, las procesa 1 a 1.
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    //receiver failed to read from the stream

                    match handle_client(stream){
                        Ok(()) => {
                            println!("Cliente cerro la conexion exitosamente.")
                        }
                        Err(e) => {
                            println!("Cliente cerro la conexion. {:?}", e);
                        }
                    }
                });
            }
            Err(_) => {
                println!("Fallo la conexion")
            }
        }
    }
    Ok(())
}

fn handle_client(stream: TcpStream) -> std::io::Result<()> {
    let mut socket = stream.try_clone()?;
    let reader = BufReader::new(stream);
    let lines = reader.lines();
    // iteramos las lineas que recibimos de nuestro cliente
    for line in lines {
        let read = line.unwrap();
        println!("Recibido: {:?}", read);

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
    }
    Ok(())
}
