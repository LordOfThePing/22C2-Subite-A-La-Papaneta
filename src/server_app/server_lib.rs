use super::client_handler::{
    default_client_handler::DefaultClientHandler, ClientHandler, ServerResponse,
};
use super::client_info::ClientInfo;
use super::repository::channel_repository::{ChannelRepository, ThreadSafeChanRepo};
use super::repository::client_repository::{ClientRepository, ThreadSafeClientRepo};
use super::thread_pool::ThreadPool;
use super::utils::bnfparser;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE};
use std::net::TcpListener;
use std::result::Result;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::thread::JoinHandle;

pub struct Server {
    pub addresses: Vec<String>,
    pub clients: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
    pub num_of_workers: usize,
    pub channels: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
}

pub type SharedClientRepo = Arc<RwLock<Box<ThreadSafeClientRepo>>>;
pub type SharedChannelRepo = Arc<RwLock<Box<ThreadSafeChanRepo>>>;
pub type ClientToServer = (usize, String);

impl Server {
    fn listen_connections(
        address: String,
        client_repository: SharedClientRepo,
        sender_client: Sender<ClientToServer>,
    ) -> Result<(), BiblicalError> {
        let listener = TcpListener::bind(address)
            .map_err(|err| -> BE { BE::new(err, "TcpListener Binding Error") })?;
        let mut threads: Vec<JoinHandle<_>> = vec![];
        //Establish connection with one client from the queue
        loop {
            if let Ok((new_stream, _address)) = listener.accept() {
                //Channels with Client Handlers
                let sender_new_client = sender_client.clone();
                let (sender_sv, receiver_client): (
                    Sender<ServerResponse>,
                    Receiver<ServerResponse>,
                ) = mpsc::channel();

                //Add new Client To Repository
                let stream_copy = new_stream
                    .try_clone()
                    .map_err(|err| -> BE { BE::new(err, "Error Cloning stream for new client") })?;
                let new_client = ClientInfo::new(Arc::new(stream_copy), sender_sv);

                let mut client_repository_lock = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let client_id = client_repository_lock.add_client(new_client);

                drop(client_repository_lock);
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

            //Join finished handles
            let mut threads_unchecked = true;
            while threads_unchecked {
                for i in 0..threads.len() {
                    if threads.get(i).unwrap().is_finished() {
                        let t = threads.remove(i);
                        t.join().unwrap();
                        println!("[SERVER] Thread Joined");
                        break;
                    }
                    if i == (threads.len() - 1) {
                        threads_unchecked = false;
                    }
                }
            }
        }
    }

    pub fn run(self) -> Result<(), BiblicalError> {
        //Crea el server en la adress pasada por parametro
        let client_repository = self.clients.clone();
        let client_repository_aux = Arc::clone(&client_repository);
        let pool = ThreadPool::new(self.num_of_workers)?;
        let channel_repository = self.channels.clone();
        let address = self.addresses[0].clone();
        let server = Arc::new(Mutex::new(self));

        let (sender_clients, receiver_server): (Sender<ClientToServer>, Receiver<ClientToServer>) =
            mpsc::channel();

        let _listened = thread::spawn(move || -> Result<(), BiblicalError> {
            Server::listen_connections(address, client_repository_aux, sender_clients)?;
            Ok(())
        });

        //Execute commands
        for command in receiver_server {
            let client_id = command.0;
            let cmd = command.1;
            let server_aux = Arc::clone(&server);
            let client_repo_aux = Arc::clone(&client_repository);
            let channel_repo_aux = Arc::clone(&channel_repository);
            pool.execute(move || -> Result<(), BiblicalError> {
                let command_obj = bnfparser::parse(cmd.clone());
                let results = match command_obj {
                    Ok(mut cmd) => {
                        let server = Arc::clone(&server_aux);
                        cmd.set_client(client_id).execute(
                            server,
                            client_repo_aux.clone(),
                            channel_repo_aux.clone(),
                        )
                    }
                    Err(parsing_error) => Ok(vec![parsing_error]),
                };

                let sender_client = client_repo_aux
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repo") })?
                    .get_client_by_id(client_id)?
                    .sender_client
                    .lock()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                    .clone();

                if let Err(_) = sender_client.send(ServerResponse::Result(results?)) {
                    println!("[SERVER] Connection error with Client {client_id}");
                    server_aux
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?
                        .quit_user(client_id, "Connection Error".to_string())?;
                }

                Ok(())
            })?;
        }
        Ok(())
    }

    pub fn quit_user(
        &mut self,
        client_id: usize,
        reason: String,
    ) -> Result<CommandResult, BiblicalError> {
        let mut channel_names = vec![];

        let channel_repository = self
            .channels
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

        for channel in channel_repository.as_iter() {
            channel_names.push(channel.name.clone());
        }

        drop(channel_repository);

        for channel_name in channel_names {
            self.remove_client_from_channel(channel_name, client_id)?;
        }

        let mut client_repository = self
            .clients
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        match client_repository.remove_by_id(client_id, reason) {
            _ => {}
        };

        Ok(cr::end_connection())
    }

    pub fn remove_client_from_channel(
        &mut self,
        channel_name: String,
        client_id: usize,
    ) -> Result<CommandResult, BiblicalError> {
        let client = self
            .clients
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repo") })?
            .get_client_by_id(client_id)?
            .clone();
        let mut channels = self
            .channels
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repo") })?;
        let mut channel_to_delete = None;
        let mut result = cr::ok();
        for channel in channels.as_iter_mut() {
            if channel.name == channel_name {
                result = channel.part_client(&client);
                if channel.is_empty() {
                    channel_to_delete = Some(channel.name.clone());
                }
            }
        }
        drop(channels);
        match channel_to_delete {
            None => Ok(cr::err_nosuchchannel(channel_name)),
            Some(name) => {
                let mut channels = self
                    .channels
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repo") })?;
                channels.remove_by_name(name)?;
                Ok(result)
            }
        }

        //CommandResult::Error("Channel ".to_string() + &channel_name + " doesn't exist\n")
    }
}
