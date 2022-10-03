use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use tp_papaneta::BNFparser::{parse, Command};

fn main() -> Result<(), ()> {
    // La address en realidad la sacariamos o de args al programa o de un archivo configuracion?
    let address = "127.0.0.1:7878";
    server_run(address).unwrap();
    Ok(())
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
        let read = line?;
        println!("Recibido: {:?}", read);

        match parse(read) {
            Command::Pass => {
                todo!("Not implemented")
            }
            Command::Nick => {
                todo!("Not implemented")
            }
            Command::User => {
                todo!("Not implemented")
            }
            Command::Oper => {
                todo!("Not implemented")
            }
            Command::Quit => {
                todo!("Not implemented")
            }
            Command::None => {
                socket.write_all("No command found\n".as_bytes())?;
            }
        }
    }
    Ok(())
}
