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
