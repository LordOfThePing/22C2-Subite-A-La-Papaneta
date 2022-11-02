use std::io::{Error, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

use crate::bnfparser;
use crate::channel::{is_channel, Channel};
use crate::client_handler::ClientHandler;
use crate::client_info::ClientInfo;
use crate::client_repository::ClientRepository;
use crate::command::command_result::{self, CommandResult};
use crate::default_client_handler::DefaultClientHandler;
use crate::thread_pool::ThreadPool;

pub struct Server {
    pub addresses: Vec<String>,
    pub clients: Arc<Mutex<Box<dyn ClientRepository + Send + Sync + 'static>>>,
    pub num_of_workers: i32,
    pub channels: Vec<Channel>,
}

impl Server {
    fn listen_connections(server_mutex: Arc<Mutex<Self>>, sender_client: Sender<(i32, String)>) {
        let server = server_mutex.lock().unwrap();
        let listener = TcpListener::bind(&server.addresses[0]).unwrap();
        let client_repository = &server.clients.clone();
        let mut threads: Vec<JoinHandle<_>> = vec![];
        //Establish connection with one client from the queue
        drop(server);
        loop {
            if let Ok((new_stream, _address)) = listener.accept() {
                //Channels with Client Handlers
                let sender_new_client = sender_client.clone();
                let (sender_sv, receiver_client): (Sender<String>, Receiver<String>) =
                    mpsc::channel();

                //Add new Client To Repository
                let new_client =
                    ClientInfo::new(Arc::new(new_stream.try_clone().unwrap()), sender_sv);
                let client_id = client_repository.lock().unwrap().add_client(new_client);
                println!("New client with id: {}", &client_id);
                let client_handler = DefaultClientHandler {};
                let handler = thread::spawn(move || {
                    match client_handler.handle_client(
                        new_stream,
                        sender_new_client,
                        receiver_client,
                        client_id,
                    ) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("Error in Client Handler: {:?}", e)
                        }
                    }
                });
                threads.push(handler);
            }
        }
    }

    pub fn run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let server = Arc::new(Mutex::new(self));
        let pool = ThreadPool::new(4).unwrap();

        let (sender_clients, receiver_server): (Sender<(i32, String)>, Receiver<(i32, String)>) =
            mpsc::channel();

        let server_aux0 = server.clone();
        let _listened = thread::spawn(move || {
            Server::listen_connections(server_aux0.clone(), sender_clients);
        });

        //Execute commands

        for command in receiver_server {
            let client_id = command.0;
            let cmd = command.1;
            let server_aux = server.clone();
            let server_aux2 = server.clone();
            pool.execute(move || {
                let result = bnfparser::parse(cmd.clone())
                    .set_client(client_id)
                    .execute(server_aux);
                let msg = match result {
                    CommandResult::Code(t) => t.clone(),
                };
                let sender_client = server_aux2
                    .lock()
                    .unwrap()
                    .clients
                    .lock()
                    .unwrap()
                    .get_client_by_id(client_id)
                    .unwrap()
                    .sender_client
                    .lock()
                    .unwrap()
                    .clone();
                sender_client.send(msg.to_string() + "\n").unwrap();
            });
        }
        Ok(())

        //Join finished handles
        /*for i in 0..threads.len() {
            if threads.get(i).unwrap().is_finished() {
                let t = threads.remove(i);
                t.join().unwrap();
                println!("Client with id {} Disconnected", i);
            }
        }*/
    }

    pub fn set_client_password(
        &mut self,
        client_id: i32,
        password: Option<String>,
    ) -> CommandResult {
        let mut clients = self.clients.lock().unwrap();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        client.set_password(password);
        CommandResult::Code(command_result::pass::OK)
    }

    pub fn set_client_nickname(
        &mut self,
        client_id: i32,
        desired_nickname: String,
    ) -> CommandResult {
        let mut clients = self.clients.lock().unwrap();
        let nickname_available = clients
            .get_client_by_nickname(desired_nickname.clone())
            .is_none();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        if client.get_password().is_some() {
            if nickname_available {
                client.set_nickname(Some(desired_nickname));
                CommandResult::Code(command_result::nick::OK)
            } else {
                let conflicting_client = clients
                    .get_client_mut_by_nickname(desired_nickname)
                    .unwrap();
                conflicting_client.set_nickname(None);
                CommandResult::Code(command_result::nick::ERR_NICKCOLLISION)
            }
        } else {
            CommandResult::Code(command_result::nick::ERR_NOPASSWORD)
        }
    }
    pub fn set_client_username(
        &mut self,
        client_id: usize,
        _prefix: Option<String>,
        username: String,
        hostname: String,
        servername: String,
        realname: String,
    ) -> CommandResult {
        let mut clients = self.clients.lock().unwrap();
        let client = clients.get_client_by_id(client_id as i32);

        if client.is_none() {
            return CommandResult::Code(command_result::ERR_NULL_CLIENT);
        }
        if client.unwrap().get_password().is_none() {
            return CommandResult::Code(command_result::user::ERR_NOPASSWORD);
        } else if client.unwrap().get_nickname().is_none() {
            return CommandResult::Code(command_result::user::ERR_NONICKNAME);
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
        let c = clients
            .get_client_mut_by_id((client_id - 1) as i32)
            .unwrap();
        c.set_username(username, hostname, servername, realname);

        CommandResult::Code(command_result::user::OK)
    }

    pub fn send_message_to_receivers(
        &mut self,
        receivers: Vec<String>,
        message: String,
        sender_id: i32,
    ) -> CommandResult {
        for receiver in receivers {
            //El receiver podria ser un channel o un generico, se haria el match del receiver aca.
            let nickname = self
                .clients
                .lock()
                .unwrap()
                .get_client_by_id(sender_id)
                .unwrap()
                .get_nickname()
                .unwrap()
                .clone();
            match is_channel(receiver.clone()) {
                true => {
                    self.handle_message_to_channel(receiver, message.clone(), nickname);
                }
                false => {
                    self.handle_message_to_client(receiver, message.clone());
                }
            }
        }
        CommandResult::Code(command_result::privmsg::OK)
    }

    fn handle_message_to_channel(&mut self, channel_name: String, message: String, sender: String) {
        match self.channels.iter().find(|ch| ch.name == channel_name) {
            None => {
                println!("Channel not found");
                //CommandResult::Error(String::from("Channel not found\n"))
            }
            Some(channel) => {
                if !channel.user_in_channel(sender.clone()) {
                    println!("User not in channel");
                    return;
                    //return CommandResult::Error("User ".to_string() + &sender.nickname.unwrap().clone() + " is not in channel " + &channel_name.clone() + "\n")
                }
                for user in &channel.clients {
                    if user.get_nickname().unwrap() == sender {
                        continue;
                    }
                    self.handle_message_to_client(user.clone().nickname.unwrap(), message.clone());
                }
                //CommandResult::Success(String::from("Mensaje enviado\n"))
            }
        }
    }

    fn handle_message_to_client(&self, client_nickname: String, message: String) {
        let mut clients = self.clients.lock().unwrap();
        match clients.get_client_mut_by_nickname(client_nickname) {
            None => {
                println!("Receiver no encontrado\n");
            }
            Some(client) => {
                self.send_message_to_client(client, message).unwrap();
            }
        }
    }

    pub fn send_message_to_client(
        &self,
        client: &mut ClientInfo,
        msg: String,
    ) -> Result<(), Error> {
        let mut client_stream = client.stream.try_clone()?;
        client_stream.write_all(msg.as_bytes())?;
        client_stream.write_all("\n".as_bytes())?;
        Ok(())
    }
    pub fn remove_client_from_channel(
        &mut self,
        channel_name: String,
        client_id: i32,
    ) -> CommandResult {
        let client = self
            .clients
            .lock()
            .unwrap()
            .get_client_by_id(client_id)
            .unwrap()
            .clone();
        for channel in &mut self.channels {
            if channel.name == channel_name {
                let result = channel.part_client(client);
                if channel.is_empty() {
                    //delete channel
                    if let Some(pos) = self.channels.iter().position(|c| c.name == channel_name) {
                        self.channels.swap_remove(pos);
                    }
                }
                return result;
            }
        }
        CommandResult::Code(command_result::part::ERR_NOSUCHCHANNEL)
        //CommandResult::Error("Channel ".to_string() + &channel_name + " doesn't exist\n")
    }

    pub fn show_names(&mut self, _channels: Option<Vec<String>>) -> CommandResult {
        //match Some->lista los usuarios de solo esos canales, None->lista los usuarios de todos lo canales
        return CommandResult::Code(command_result::ERR_NOT_IMPLEMENTED);
    }

    pub fn list_channels(&mut self, _channels: Option<Vec<String>>) -> CommandResult {
        //match Some->lista solo esos canales, None->lista todos
        return CommandResult::Code(command_result::ERR_NOT_IMPLEMENTED);
    }
    pub fn set_operator(&mut self, client_id: usize, user: String, pass: String) -> CommandResult {
        let mut clients = self.clients.lock().unwrap();
        let client = clients.get_client_by_id(client_id as i32);

        if client.is_none() {
            return CommandResult::Code(command_result::ERR_NULL_CLIENT);
        }

        let tuser = client.unwrap().get_username();
        let tpass = client.unwrap().get_password();
        if tpass.is_none() {
            return CommandResult::Code(command_result::oper::ERR_NOPASSWORD);
        } else if client.unwrap().get_nickname().is_none() {
            return CommandResult::Code(command_result::oper::ERR_NONICKNAME);
        } else if tuser.is_none() {
            return CommandResult::Code(command_result::oper::ERR_NOUSERNAME);
        }

        if tuser.unwrap() != user || tpass.unwrap() != pass {
            return CommandResult::Code(command_result::oper::ERR_PASSWDMISMATCH);
        }
        drop(client);

        match self
            .clients
            .lock()
            .unwrap()
            .get_client_mut_by_id((client_id - 1) as i32)
        {
            Some(cl) => {
                cl.set_operator();
                return CommandResult::Code(command_result::oper::OK);
            }
            None => CommandResult::Code(command_result::ERR_NULL_CLIENT),
        }
    }
}
