use std::io::{Error, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

use crate::client_handler::ClientHandler;
use crate::client_info::ClientInfo;
use crate::command::CommandResult;
use crate::default_client_handler::DefaultClientHandler;

pub struct Server {
    pub addresses: Vec<String>,
    pub clients_info: Arc<Mutex<Vec<Arc<Mutex<ClientInfo>>>>>,
}

impl Server {
    pub fn run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let listener = TcpListener::bind(&self.addresses[0])?;
        //Por cada cliente que se quiere conectar al servidor, si se conecta con exito se imprime por pantalla
        //conexion establecida. Sin embargo, las procesa 1 a 1.
        let server = Arc::new(Mutex::new(self));
        let mut threads: Vec<JoinHandle<_>> = vec![];

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {

                    let new_client = ClientInfo::new(Arc::new(stream.try_clone().unwrap()));
                    let mut guard = server.lock().unwrap();
                    let client_id = guard.add_client(&new_client);
                    println!("New client with id: {}", &client_id);
                    drop(guard);
                    let server_cpy = server.clone();
                    let client_handler = DefaultClientHandler {};
                    let handler = thread::spawn(move || {
                        match client_handler.handle_client(stream, server_cpy, client_id) {
                            //Cuando el cliente cierra la conexion por algun motivo
                            //Deberiamos eliminarlo de la lista de clientes.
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
        for handler in threads {
            handler.join().unwrap();
        }
        Ok(())
    }

    pub fn add_client(&mut self, new_client: &ClientInfo) -> usize {
        let mut vec = self.clients_info.lock().unwrap();
        let new_client_aux = new_client.clone();
        vec.push(Arc::new(Mutex::new(new_client_aux)));
        vec.len()
    }

    pub fn get_client(&mut self, client_id: usize) -> Option<Arc<Mutex<ClientInfo>>> {
        let vec = &self.clients_info.lock().unwrap();
        let client_info = vec.get(client_id - 1);
        client_info.cloned()
    }

    pub fn set_client_password(
        &mut self,
        client_id: usize,
        password: Option<String>,
    ) -> CommandResult {
        let vec = self.clients_info.lock().unwrap();
        match vec.get(client_id - 1) {
            Some(client_mutex) => {
                let mut client = client_mutex.lock().unwrap();
                client.set_password(password);
                CommandResult::Success("Contraseña Guardada\n".to_string())
            }
            None => CommandResult::Error("Error Guardando Contraseña\n".to_string()),
        }
    }

    pub fn get_client_by_nickname(&mut self, nickname: String) -> Option<Arc<Mutex<ClientInfo>>> {
        let vec_mutex = self.clients_info.clone();
        let vec = vec_mutex.lock().unwrap();
        for client in vec.iter() {
            if client.lock().unwrap().get_nickname() == Some(nickname.clone()) {
                // drop(vec);
                return Some(client.to_owned());
            }
        }
        None
    }

    pub fn set_client_nickname(
        &mut self,
        client_id: usize,
        desired_nickname: String,
    ) -> CommandResult {
        let client_mutex = self.get_client(client_id);
        if client_mutex.is_none() {
            return CommandResult::Error("No se econtró el usuario\n".to_string());
        }
        let client_mutex = client_mutex.unwrap();
        let client = client_mutex.lock().unwrap();

        if client.get_password().is_none() {
            return CommandResult::Error("Debe introducir su contraseña primero\n".to_string());
        }

        drop(client);
        match self.get_client_by_nickname(desired_nickname.clone()) {
            Some(c) => {
                c.lock().unwrap().set_nickname(None);
                CommandResult::Error("El nickname estaba en uso\n".to_string())
            }

            None => {
                let client_mutex = self.get_client(client_id).unwrap();
                let mut client = client_mutex.lock().unwrap();
                client.set_nickname(Some(desired_nickname));
                CommandResult::Success("Nickname guardado\n".to_string())
            }
        }
    }
    pub fn send_message_to_receivers(&mut self, receivers: Vec<String>, message: String) -> CommandResult{
        for receiver in receivers{
            //El receiver podria ser un channel o un generico, se haria el match del receiver aca.
            match self.get_client_by_nickname(receiver.to_string()){
                None => {
                    println!("Receiver no encontrado\n");
                }
                Some(client) => {

                    self.send_message_to_client(client.lock().unwrap().clone(), message.clone()).unwrap();
                }
            }
        }
        CommandResult::Success(String::from("Mensaje enviado\n"))

    }

    pub fn send_message_to_client(&mut self, client: ClientInfo, msg: String) -> Result<(),Error> {
        let mut client_stream = client.stream.try_clone()?;
        client_stream.write_all(msg.as_bytes())?;
        client_stream.write_all("\n".as_bytes())?;
        Ok(())
    }

}
