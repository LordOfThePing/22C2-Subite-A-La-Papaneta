//! Se conecta mediante TCP a la dirección asignada por argv.
//! Lee lineas desde stdin y las manda mediante el socket.
use crate::client_view_controller::ClientViewController;
use crate::observer::Observer;
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::io::{Error, ErrorKind};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

pub struct Client {
    // username: String,
    // nickname: String,
    pub sv_hostname: Option<String>,
    pub socket: Option<TcpStream>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Client {
        Client {
            sv_hostname: None,
            socket: None,
        }
    }
    pub fn connect(&mut self, server_ip: String) -> Result<(), Error> {
        let socket = TcpStream::connect(&server_ip)?;
        self.socket = Some(socket);
        self.sv_hostname = Some(server_ip);
        Ok(())
    }

    pub fn listen(
        &self,
        wrapped_observers: Vec<Arc<Mutex<ClientViewController>>>,
    ) -> Result<JoinHandle<()>, Error> {
        match &self.socket {
            Some(s) => {
                let listen_socket = s.try_clone()?;
                let handle = thread::spawn(move || {
                    let reader = BufReader::new(listen_socket);
                    let lines = reader.lines();
                    // iteramos las lineas que recibimos de nuestro cliente
                    for line in lines {
                        match line {
                            Ok(line) => {
                                println!("Recibido del server: {:?}", line);
                                for wrapped_observer in wrapped_observers.clone() {
                                    let mut observer = wrapped_observer.lock().unwrap();
                                    observer.on_notify(line.clone());
                                }
                            }
                            Err(e) => {
                                println!("Se corto la conexion: {:?}", e);
                                break;
                            }
                        }
                    }
                });
                Ok(handle)
            }

            None => Err(Error::new(ErrorKind::Other, "No hay socket para escuchar")),
        }
    }

    pub fn write(&mut self, line: String) -> Result<(), Error> {
        match &mut self.socket {
            Some(s) => {
                // lines nos devuelve un iterador de Result(string), agarramos el string adentro
                println!("Enviando: {:?}", line);
                s.write_all(line.as_bytes())?;
                // El reader le quita el salto de linea, así que se lo mando aparte
                s.write_all("\n".as_bytes())?;
                Ok(())
            }
            None => Err(Error::new(ErrorKind::Other, "No hay socket para escribir")),
        }
    }
}

// fn main() -> Result<(), Error> {
//     let argv = args().collect::<Vec<String>>();
//     let address;
//     if argv.len() != CLIENT_ARGS {
//         if argv.len() == 1 {
//             address = String::from("127.0.0.1:7878");
//         } else {
//             println!("Cantidad de argumentos inválido");
//             let app_name = &argv[0];
//             println!("{:?} <host> <puerto>", app_name);
//             return Err(Error::new(
//                 ErrorKind::Other,
//                 "Cantidad de argumentos invalidos",
//             ));
//         }
//     } else {
//         address = argv[1].clone() + ":" + &argv[2];
//     }

//     let mut client = Client {
//         sv_hostname: None,
//         socket: None,
//     };
//     println!("Conectándome a {:?}", address);
//     //Hago 2 threads, uno para leer del stdin y mandarlo al server y otro para leer lo que nos mande el server
//     client.connect(address)?;
//     let listen_handle = client.listen()?;
//     client.write(&mut stdin())?;
//     listen_handle.join().unwrap();
//     Ok(())
// }
