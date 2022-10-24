use std::io::{Error, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, RwLock};
use std::thread;
use std::thread::JoinHandle;

use crate::bnfparser;
use crate::client_handler::ClientHandler;
use crate::client_info::ClientInfo;
use crate::client_repository::ClientRepository;
use crate::command::CommandResult;
use crate::default_client_handler::DefaultClientHandler;

pub struct Server {
    pub addresses: Vec<String>,
    pub clients: Arc<RwLock<dyn ClientRepository>>,
    pub num_of_workers: i32,
}

impl Server {
    pub fn run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let listener = TcpListener::bind(&self.addresses[0])?;
        listener.set_nonblocking(true).unwrap();
        let mut server = self;
        let client_repository = server.clients.clone();
        let mut threads: Vec<JoinHandle<_>> = vec![];
        let mut channel_pairs: Vec<(Sender<String>, Receiver<(i32, String)>)> = vec![];
        loop {
            //Establish connection with one client from the queue
            if let Ok(new_stream) = listener.accept() {
                //Channels with Client Handlers
                let (tx, rx): (Sender<(i32, String)>, Receiver<(i32, String)>) =
                    mpsc::channel();
                let (tx2, rx2): (Sender<String>, Receiver<String>) = mpsc::channel();
                channel_pairs.push((tx2, rx));
                //Add new Client To Repository
                let new_client = ClientInfo::new(Arc::new(new_stream.0.try_clone().unwrap()));
                let client_id = client_repository.write().unwrap().add_client(new_client);
                println!("New client with id: {}", &client_id);
                let client_handler = DefaultClientHandler {};
                let handler = thread::spawn(move || {
                    match client_handler.handle_client(new_stream.0, tx, rx2, client_id) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("Error in Client Handler: {:?}", e)
                        }
                    }
                });
                threads.push(handler);
            }

            //Execute commands
            for channel_pair in &channel_pairs {
                let (tx, rx) = &channel_pair;
                if let Ok((client_id, cmd)) = rx.try_recv(){
                    let result = bnfparser::parse(cmd)
                        .set_client(client_id)
                        .execute(&mut server);
                    let msg = match result {
                        CommandResult::Success(t) => t.clone(),
                        CommandResult::Error(t) => t.clone(),
                    };
                    tx.send(msg);                    
                }
            }

            //Join finished handles
            for i in 0..threads.len() {
                if threads.get(i).unwrap().is_finished() {
                    let t = threads.remove(i);
                    t.join().unwrap();
                    println!("Client with id {} Disconnected", i);
                }
            }
        }
    }

    pub fn set_client_password(
        &mut self,
        client_id: i32,
        password: Option<String>,
    ) -> CommandResult {
        let mut clients = self.clients.write().unwrap();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        client.set_password(password);
        CommandResult::Success("Contraseña Guardada\n".to_string())
    }

    pub fn set_client_nickname(
        &mut self,
        client_id: i32,
        desired_nickname: String,
    ) -> CommandResult {
        let mut clients = self.clients.write().unwrap();
        let nickname_available = clients
            .get_client_by_nickname(desired_nickname.clone())
            .is_none();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        if client.get_password().is_some() {
            if nickname_available {
                client.set_nickname(Some(desired_nickname));
                CommandResult::Success("Nickname guardado\n".to_string())
            } else {
                let conflicting_client = clients
                    .get_client_mut_by_nickname(desired_nickname)
                    .unwrap();
                conflicting_client.set_nickname(None);
                CommandResult::Error("El nickname estaba en uso\n".to_string())
            }
        } else {
            CommandResult::Error("Debe introducir una contraseña primero\n".to_string())
        }
    }
    pub fn set_client_username(
        &mut self,
        client_id: usize,
        prefix: Option<String>,
        username: String,
        hostname: String,
        servername: String,
        realname: String
    ) -> CommandResult {

        let client_mutex = self.get_client(client_id);
        if client_mutex.is_none() {
            return CommandResult::Error("No se encontró el usuario\n".to_string());
        }

        //
        // Si el que envia el comando es un usuario, no debe haber prefio NICKNAME 
        //              Si es un server (server -> server), debe especificarlo. 
        //
        //if prefix == None && emisor == server{
        //    return CommandResult::Error("El primer parámetro debe ser un Nickname válido con prefijo ':'\n".to_string());
        //}
        //else if prefix == Some() && emisor == client {
        //    return CommandResult::Error("No debe incluir Nickname\n".to_string());
        //}

        match self.get_client_by_nickname(prefix.unwrap()) {
            Some(c) => {

                let mut client = c.lock().unwrap();
                client.set_username(
                    username,
                    hostname,
                    servername,
                    realname
                );
                CommandResult::Success("Username guardado\n".to_string())
            }
            None => {
                CommandResult::Error(
                    "No existe el Nickname ingresado\n".to_string())
            }
        }

    }


    pub fn send_message_to_receivers(&mut self, receivers: Vec<String>, message: String) -> CommandResult{
        for receiver in receivers{
            //El receiver podria ser un channel o un generico, se haria el match del receiver aca.
            let mut clients = self.clients.write().unwrap();

            match clients.get_client_mut_by_nickname(receiver.to_string()){
                None => {
                    println!("Receiver no encontrado\n");
                }
                Some(client) => {

                    self.send_message_to_client(client, message.clone()).unwrap();
                }
            }
        }
        CommandResult::Success(String::from("Mensaje enviado\n"))
    }

    pub fn send_message_to_client(&self, client: &mut ClientInfo, msg: String) -> Result<(),Error> {
        let mut client_stream = client.stream.try_clone()?;
        client_stream.write_all(msg.as_bytes())?;
        client_stream.write_all("\n".as_bytes())?;
        Ok(())
    }

    pub fn set_operator(&mut self, client_id: usize, user: String, pass: String) -> CommandResult {

        let client_mutex = self.get_client(client_id);
        if client_mutex.is_none() {
            return CommandResult::Error("No se encontró el usuario\n".to_string());
        }
        let client_mutex = client_mutex.unwrap();
        let client = client_mutex.lock().unwrap();

        if client.get_password().is_none() {
            return CommandResult::Error("El usuario no tiene asignada una contraseña\n".to_string());
        }

        drop(client);
        
        let vec = self.clients_info.lock().unwrap();
        match vec.get(client_id - 1) {
            Some(client_mutex) => {
                let mut client = client_mutex.lock().unwrap();
                client.set_operator();
                CommandResult::Success("El usuario es ahora Operador\n".to_string())
            }
            None => CommandResult::Error("Error seteando Operador a usuario\n".to_string()),
        }

    }

}
