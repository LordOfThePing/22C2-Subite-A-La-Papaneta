//! Se conecta mediante TCP a la dirección asignada por argv.
//! Lee lineas desde stdin y las manda mediante el socket.

use std::env::args;
use std::io::Write;
use std::io::{stdin, Error, ErrorKind};
use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;
use std::thread;
use std::thread::JoinHandle;

static CLIENT_ARGS: usize = 3;

fn main() -> Result<(), Error> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Cantidad de argumentos inválido");
        let app_name = &argv[0];
        println!("{:?} <host> <puerto>", app_name);
        return Err(Error::new(
            ErrorKind::Other,
            "Cantidad de argumentos invalidos",
        ));
    }

    let address = argv[1].clone() + ":" + &argv[2];
    println!("Conectándome a {:?}", address);
    //Hago 2 threads, uno para leer del stdin y mandarlo al server y otro para leer lo que nos mande el server
    let socket = TcpStream::connect(address)?;
    //Es necesario clonar el socket ya que el thread toma ownership y no se puede utilizar en el otro.
    let socket2 = socket.try_clone()?;
    //Hago un vector de threads para joinear despues(Podria no ser necesario)
    let mut threads: Vec<JoinHandle<_>> = vec![];
    //Thread de lectura del stdin
    let handler_client_run = thread::spawn(move || match client_run(socket, &mut stdin()) {
        Ok(()) => {
            println!("Servidor cerrado exitosamente.")
        }
        Err(e) => {
            println!("Servidor cerrado. {:?}", e);
        }
    });
    threads.push(handler_client_run);
    //Thread de lectura del server
    let handler_client_receive = thread::spawn(move || match client_receive(socket2) {
        Ok(()) => {
            println!("Servidor cerrado exitosamente.")
        }
        Err(e) => {
            println!("Servidor cerrado. {:?}", e);
        }
    });
    threads.push(handler_client_receive);
    for thread in threads.into_iter() {
        thread.join().expect("Thread Panicked");
    }
    Ok(())
}

/// Client run recibe una dirección y cualquier cosa "legible"
/// Esto nos da la libertad de pasarle stdin, un archivo, incluso otro socket
fn client_run(mut socket: TcpStream, stream: &mut dyn Read) -> std::io::Result<()> {
    // Vamos a usar un BufReader para comodidad de leer lineas
    // Notar que como el stream es de tipo `Read`, podemos leer de a bytes.
    // BufReader nos provee una capa de abstracción extra para manejarnos con strings
    let reader = BufReader::new(stream);
    for line in reader.lines().flatten() {
        // lines nos devuelve un iterador de Result(string), agarramos el string adentro
        println!("Enviando: {:?}", line);
        socket.write_all(line.as_bytes())?;
        // El reader le quita el salto de linea, así que se lo mando aparte
        socket.write_all("\n".as_bytes())?;
        //Como catcheamos afuera si hay error, no es necesario el match aca
        /*match socket.write(line.as_bytes()) {
            Ok(_) => {socket.write("\n".as_bytes())?;}
            Err(e) => {println!("Servidor cerradoAAA. {:?}", e)}
        }*/
    }
    Ok(())
}
fn client_receive(socket: TcpStream) -> Result<(), Error> {
    let reader = BufReader::new(socket);
    let lines = reader.lines();
    // iteramos las lineas que recibimos de nuestro cliente
    for line in lines {
        println!("Recibido del server: {:?}", line?);
    }
    Ok(())
}
