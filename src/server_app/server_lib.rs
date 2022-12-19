//! Server structure and handling of its connections
use super::channel::Channel;
use super::client_handler::{
    default_client_handler::DefaultClientHandler, ClientHandler, ServerResponse,
};
use std::io::{BufRead, BufReader, ErrorKind, Write};

use super::client_info::ClientInfo;
use super::repository::channel_repository::{ChannelRepository, ThreadSafeChanRepo};
use super::repository::client_repository::{ClientRepository, ThreadSafeClientRepo};

use super::thread_pool::ThreadPool;
use super::utils::{self, bnfgenerator, bnfparser};
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE};
use crate::server_app::connection_info::{ConnectionInfo, ConnectionType};
use crate::server_app::repository::connection_repository::{
    ConnectionRepository, ThreadSafeConnectionRepo,
};
use crate::server_app::repository::server_repository::{ServerRepository, ThreadSafeServerRepo};
use crate::server_app::server_info::ServerInfo;
use std::net::{TcpListener, TcpStream};
use std::result::Result;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::JoinHandle;
use std::{io, thread};

/// Structure that models any Server in the net
///
/// Keeps track of and updates any incoming connections to it, whether it be a
/// server o a client, via the use of the various defined repositories.
pub struct Server {
    pub addresses: Vec<String>,
    pub clients: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
    pub num_of_workers: usize,
    pub channels: Arc<RwLock<Box<dyn ChannelRepository + Send + Sync>>>,
    pub connections: Arc<RwLock<Box<dyn ConnectionRepository + Send + Sync>>>,
    pub servers_connected: Arc<RwLock<Box<dyn ServerRepository + Send + Sync>>>,
    pub server_principal: Option<String>, //Address del server principal o None
    pub name_server_principal: Option<String>, //Nombre del server principal o None
    pub password_to_connect: Option<String>,
    pub servername: String,
}

pub type SharedClientRepo = Arc<RwLock<Box<ThreadSafeClientRepo>>>;
pub type SharedChannelRepo = Arc<RwLock<Box<ThreadSafeChanRepo>>>;
pub type SharedConnectionRepo = Arc<RwLock<Box<ThreadSafeConnectionRepo>>>;
pub type SharedServerRepo = Arc<RwLock<Box<ThreadSafeServerRepo>>>;
pub type ClientToServer = (usize, String);

impl Server {
    /// Listens for incoming connections in the address given and registers it in the connection repository
    fn listen_connections(
        address: String,
        connection_repository: SharedConnectionRepo,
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
                //Una nueva conexion no es necesariamente de un cliente, puede ser un server
                //Tener un vector de conexiones, uno de clientes y uno de servers
                //Y que se agregue clientes al repositorio cuando manda el combo PASS-NICK-USER
                //Y server a repo de server cuando mandan PASS-SERVER
                //Como tenemos el ID, creo que es posible clonar el sender_sv.
                //CONEXION -> SENDER, CONECTION INFO?
                //SI CONECTION INFO ES NULL NO DEJAR QUE HAGA NADA?
                //Add new Client To Repository

                let new_connection = ConnectionInfo::new(sender_sv);

                let mut connection_repository_lock = connection_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                let connection_id = connection_repository_lock.add_connection(new_connection);

                drop(connection_repository_lock);
                println!("New client with id: {}", &connection_id);
                let client_handler = DefaultClientHandler {};
                let handler = thread::spawn(move || {
                    let stream_out = match new_stream.try_clone() {
                        Ok(cloned_stream) => cloned_stream,
                        Err(_e) => {
                            println!("Couldn't clone TCP Stream");
                            return;
                        }
                    };

                    if let Err(err) = client_handler.handle_client(
                        new_stream,
                        stream_out,
                        sender_new_client,
                        receiver_client,
                        connection_id,
                    ) {
                        println!("Error in Client Handler: {:?}", err)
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

    /// Once a server is setup, it is ready to run.
    ///
    /// Runs a loop indefinitely with many threads taking care of varying responsibilities:
    ///
    /// -1 Listening for new incoming connections to the server, from either a client or another server.
    /// This is done by calling the function listen_connections() internally.
    ///
    /// -2 Handling the client side of the interaction via a ClientHandler.
    ///
    /// -3..* A Thread Pool for the execution of incoming command requests.
    ///
    ///
    /// Execution stops when an unrecoverable error is encountered, or when the server is closed.
    pub fn run(self) -> Result<(), BiblicalError> {
        let client_repository = self.clients.clone();
        let connection_repository = self.connections.clone();
        let connection_repository_aux = Arc::clone(&connection_repository);
        let mut pool = ThreadPool::new(self.num_of_workers)?;
        let channel_repository = self.channels.clone();
        let server_repository = self.servers_connected.clone();
        let address = self.addresses[0].clone();

        let (sender_clients, receiver_server): (Sender<ClientToServer>, Receiver<ClientToServer>) =
            mpsc::channel();

        //Antes de hacer nada, me fijo si soy el sv principal o no.
        if let Some(address_sv) = self.server_principal.clone() {
            //Si no lo soy (Osea, tengo un sv principal)
            //Debo conectarme a este y avisarle que soy un server mandando los mensajes correspondientes
            //Si me rebota, tengo que quitear. Agregar servername a archivo config
            //Agregar a mano el server al q nos conectamos a connection repo, server repo y armar un client handler
            if self.password_to_connect.is_none() {
                return Err(BE::new(
                    io::Error::new(ErrorKind::Other, "Archivo invalido"),
                    "Server secundario sin password para conectarse",
                ));
            }

            let socket = TcpStream::connect(address_sv)
                .map_err(|err| -> BE { BE::new(err, "Error al conectarse al server principal") })?;

            match self.connect_to_server(&socket) {
                Ok(_) => {
                    println!("Conectado con exito");
                    let sender_new_client = sender_clients.clone();
                    let (sender_sv, receiver_client): (
                        Sender<ServerResponse>,
                        Receiver<ServerResponse>,
                    ) = mpsc::channel();
                    //sender_sv
                    let new_connection = ConnectionInfo {
                        sender_client: Arc::new(Mutex::new(sender_sv.clone())),
                        con_type: ConnectionType::Server,
                        con_pass: None,
                        con_name: self.name_server_principal.clone(),
                    };
                    let mut connection_repository_lock = connection_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                    let connection_id = connection_repository_lock.add_connection(new_connection);
                    drop(connection_repository_lock);
                    let new_sv = ServerInfo {
                        sender_client: Arc::new(Mutex::new(sender_sv)),
                        server_name: self.name_server_principal.clone().unwrap(),
                        adyacent_server_name: self.name_server_principal.clone().unwrap(),
                    };
                    let mut server = server_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                    server.add_server(new_sv);
                    drop(server);
                    //println!("Agregamos al server principal con connection id: {}", &connection_id);
                    let client_handler = DefaultClientHandler {};
                    thread::spawn(move || {
                        let stream_out = match socket.try_clone() {
                            Ok(cloned_stream) => cloned_stream,
                            Err(_) => {
                                println!("Couldn't clone Stream for Main Server");
                                return;
                            }
                        };
                        match client_handler.handle_client(
                            socket,
                            stream_out,
                            sender_new_client,
                            receiver_client,
                            connection_id,
                        ) {
                            Ok(_) => {}
                            Err(e) => {
                                println!("Error in Client Handler: {:?}", e)
                            }
                        }
                    });
                }
                Err(e) => {
                    return Err(e);
                }
            }
        }

        let server = Arc::new(Mutex::new(self));
        let _listened = thread::spawn(move || -> Result<(), BiblicalError> {
            Server::listen_connections(address, connection_repository_aux, sender_clients)?;
            Ok(())
        });

        //Execute commands
        for command in receiver_server {
            let connection_id = command.0;
            let cmd = command.1;
            let server_aux = Arc::clone(&server);
            //Agregar connect repo al command execute, si no esta logeado devolver error si intenta
            //usar comandos que no sean pass/nick/user/server
            //Creo que se puede sacar al server de las ejecuciones
            let connect_repo_aux = Arc::clone(&connection_repository);
            let client_repo_aux = Arc::clone(&client_repository);
            let channel_repo_aux = Arc::clone(&channel_repository);
            let server_repo_aux = Arc::clone(&server_repository);
            if let Err(err) = pool.execute(move || -> Result<(), BiblicalError> {
                let mut sv_expects_response = false;
                let command_obj = bnfparser::parse(cmd.clone());
                let results = match command_obj {
                    Ok(mut cmd) => {
                        sv_expects_response = cmd.server_expects_response();
                        let server = Arc::clone(&server_aux);
                        cmd.set_connection(connection_id).execute(
                            server,
                            connect_repo_aux.clone(),
                            client_repo_aux.clone(),
                            channel_repo_aux.clone(),
                            server_repo_aux.clone(),
                        )?
                    }
                    Err(parsing_error) => vec![parsing_error],
                };

                let connection_repository = connect_repo_aux.read().map_err(|err| -> BE {
                    BE::new(err, "Couldn't read from connection repository")
                })?;

                if let Ok(connection) = connection_repository.get_connection_by_id(connection_id) {
                    if matches!(connection.con_type, ConnectionType::Server) && !sv_expects_response
                    {
                        // println!("[START OF OMMITED RESPONSE]");
                        // for r in results{
                        // println!("{:?}", r);
                        // }
                        // println!("[END]");
                        return Ok(());
                    }

                    let sender = connection
                        .sender_client
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?;

                    sender
                        .send(ServerResponse::Result(results))
                        .map_err(|err| -> BE { BE::new(err, "Error sending via channel") })?;
                }

                Ok(())
            }) {
                pool.shutdown();
                return Err(err);
            }
        }
        Ok(())
    }

    pub fn quit_user(
        &mut self,
        nickname: String,
        reason: String,
    ) -> Result<CommandResult, BiblicalError> {
        let channel_repository = self
            .channels
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;

        let channel_names: Vec<String> = channel_repository
            .as_iter()
            .map(|channel| channel.name.clone())
            .collect();

        drop(channel_repository);

        for channel_name in channel_names {
            self.remove_client_from_channel(channel_name, nickname.clone())?;
        }

        let mut client_repository = self
            .clients
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        client_repository.remove_by_nickname(nickname, reason)?;
        drop(client_repository);

        Ok(cr::end_connection())
    }

    pub fn remove_client_from_channel(
        &mut self,
        channel_name: String,
        nickname: String,
    ) -> Result<CommandResult, BiblicalError> {
        let client = self
            .clients
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repo") })?
            .get_client_by_nickname(nickname)?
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
    fn connect_to_server(&self, mut socket: &TcpStream) -> Result<(), BiblicalError> {
        let mut reader = BufReader::new(socket);

        let password = self.password_to_connect.clone().unwrap();
        let command = format!("PASS {}\n", password);
        socket
            .write_all(command.as_bytes())
            .map_err(|err| -> BE { BE::new(err, "Error al escribir al server principal") })?;

        let mut buf = String::new();
        reader.read_line(&mut buf).unwrap();
        if buf != cr::ok().to_string() {
            return Err(BE::new(
                io::Error::new(ErrorKind::Other, "Error en la conexion"),
                "Error al comunicarse con server principal",
            ));
        }
        buf = String::new();
        let servername = self.servername.clone();
        let command = format!("SERVER {}\n", servername);
        socket
            .write_all(command.as_bytes())
            .map_err(|err| -> BE { BE::new(err, "Error al escribir al server principal") })?;
        reader.read_line(&mut buf).unwrap();
        if buf != cr::ok().to_string() {
            return Err(BE::new(
                io::Error::new(ErrorKind::Other, "Error en la conexion"),
                "Password incorrecta",
            ));
        }

        Ok(())
    }

    pub fn get_all_records(&self) -> Vec<String> {
        let mut records = vec![];
        let client_repo = match self.clients.read() {
            Ok(c_repo) => c_repo,
            Err(_) => return vec![],
        };
        let channel_repo = match self.channels.read() {
            Ok(c_repo) => c_repo,
            Err(_) => return vec![],
        };

        if client_repo.get_size() > 0 {
            for client in client_repo.as_iter() {
                records.append(&mut get_records_for_client(client));
            }
        } else {
            records.push("No Clients on Server\n".to_string());
        }

        if channel_repo.get_size() > 0 {
            for channel in channel_repo.as_iter() {
                records.append(&mut get_records_for_channel(channel, &self.servername));
            }
        } else {
            records.push("No Channels on Server\n".to_string());
        }
        records
    }
}

fn get_records_for_client(client: &ClientInfo) -> Vec<String> {
    let mut records = vec![];

    //User credentials
    let user_msg = utils::bnfgenerator::user_msg(
        &client.get_nickname().unwrap(),
        &client.get_username().unwrap(),
        &client.get_hostname().unwrap(),
        &client.get_servername().unwrap(),
        &client.get_realname().unwrap(),
    );

    records.push(user_msg);

    //Away
    if client.get_away_msg().is_some() {
        let away_msg = utils::bnfgenerator::away_msg(
            &client.get_nickname().unwrap(),
            &client.get_away_msg().unwrap(),
        );
        records.push(away_msg);
    }

    //Oper Priv
    if client.oper {
        let oper_msg = bnfgenerator::user_mode_msg(
            &client.get_nickname().unwrap(),
            &client.get_nickname().unwrap(),
            "+o",
        );
        records.push(oper_msg);
    }

    //Visibility
    if client.invisible {
        let invis_msg = bnfgenerator::user_mode_msg(
            &client.get_nickname().unwrap(),
            &client.get_nickname().unwrap(),
            "+i",
        );
        records.push(invis_msg);
    }

    //Server Notices & Receive wallops
    //...

    records
}

fn get_records_for_channel(channel: &Channel, servername: &str) -> Vec<String> {
    let mut records = vec![];
    let nicknames_from_channel = channel
        .clients
        .iter()
        .filter_map(|client| client.get_nickname());

    let oper_nicknames: Vec<String> = nicknames_from_channel
        .clone()
        .filter(|nick| channel.is_oper(nick.clone()))
        .collect();

    //println!("oper_nicknames: {:?}", oper_nicknames);
    let nick_from_oper = match oper_nicknames.first() {
        Some(nick) => nick.clone(),
        None => format!("<SERVER_{servername}>"),
    };

    let key = match channel.key.clone() {
        None => vec![],
        Some(key) => vec![key],
    };

    //Create channel with any oper as creator
    let first_join_msg =
        bnfgenerator::join_msg(&nick_from_oper, vec![channel.name.clone()], key.clone());
    records.push(first_join_msg);

    //Join all other members
    for nick in nicknames_from_channel
        .clone()
        .into_iter()
        .filter(|nick| nick != &nick_from_oper)
    {
        let join_msg = bnfgenerator::join_msg(&nick, vec![channel.name.clone()], key.clone());
        records.push(join_msg);
    }

    //Set corresponding members as opers
    for nick in nicknames_from_channel
        .into_iter()
        .filter(|nick| channel.is_oper(nick.clone()))
    {
        let join_msg = bnfgenerator::channel_mode_msg("".to_string(), &channel.name, "+o", &nick);
        records.push(join_msg);
    }

    //Topic
    if let Some(topic) = channel.get_topic() {
        let topic_msg = bnfgenerator::topic_msg(&nick_from_oper, &channel.name, Some(topic));
        records.push(topic_msg);
    }

    //Other channel modes
    if let Some(modes_msg) = forge_mode_combination(channel) {
        records.push(modes_msg);
    }

    //Client limit
    if let Some(lim) = channel.get_limit() {
        let limit_msg =
            bnfgenerator::channel_mode_msg("".to_string(), &channel.name, "+l", &lim.to_string());
        records.push(limit_msg);
    }

    //Banmask
    for mask in channel.get_banmask() {
        let bmask_msg = bnfgenerator::channel_mode_msg("".to_string(), &channel.name, "+b", &mask);
        records.push(bmask_msg);
    }

    for nickname in channel.get_whitelist() {
        let whitelist_msg =
            bnfgenerator::channel_mode_msg("".to_string(), &channel.name, "+v", &nickname);
        records.push(whitelist_msg);
    }

    records
}

fn forge_mode_combination(channel: &Channel) -> Option<String> {
    let mut new_mode = "+".to_string();

    if channel.is_private() {
        new_mode += "p";
    }
    if channel.is_invite_only() {
        new_mode += "i";
    }
    if channel.is_topic_only_oper() {
        new_mode += "t";
    }
    if channel.is_secret() {
        new_mode += "s";
    }
    if channel.is_moderated() {
        new_mode += "m";
    }

    if new_mode.len() > 1 {
        let mode_msg = bnfgenerator::channel_mode_msg("".to_string(), &channel.name, &new_mode, "");
        Some(mode_msg)
    } else {
        None
    }
}
#[cfg(test)]
mod test {
    use crate::server_app::{
        channel::Channel,
        client_info::ClientInfo,
        repository::{channel_repository::ChannelRepository, client_repository::ClientRepository},
        server_lib::{
            Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
        },
    };
    use std::sync::{Arc, RwLock};

    #[test]
    fn get_records_for_client_works() {
        let mut client_repository =
            crate::server_app::repository::client_repository::client_vector::new();
        let mut channel_repository =
            crate::server_app::repository::channel_repository::channel_map::new();
        let connection_repository =
            crate::server_app::repository::connection_repository::connection_map::new();
        let server_repository = crate::server_app::repository::server_repository::server_map::new();

        let client1 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER1".to_string()),
            hostname: Some("123.456.789.100".to_string()),
            servername: Some("TestServer".to_string()),
            adyacent_servername: None,
            realname: Some("John Backus".to_string()),
            nickname: Some("user1".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
        };

        let client2 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER2".to_string()),
            hostname: Some("123.456.789.102".to_string()),
            servername: Some("TestServer".to_string()),
            adyacent_servername: None,
            realname: Some("John Travolta".to_string()),
            nickname: Some("user2".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: true,
        };

        let client3 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER3".to_string()),
            hostname: Some("123.456.400.100".to_string()),
            servername: Some("TestServer2".to_string()),
            adyacent_servername: None,
            realname: Some("Peter Pan".to_string()),
            nickname: Some("user3".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: false,
            active: true,
            channels_joined: 1,
            away_msg: Some("Out for lunch".to_string()),
            quit_msg: None,
            invisible: false,
        };

        let client4 = ClientInfo {
            filepath: "".to_string(),
            username: Some("USER4".to_string()),
            hostname: Some("123.456.333.100".to_string()),
            servername: Some("TestServer".to_string()),
            adyacent_servername: None,
            realname: Some("Mary Hill".to_string()),
            nickname: Some("user4".to_string()),
            receives_notices: false,
            receives_wallops: false,
            password: Some("pass".to_string()),
            sender_client: None,
            oper: true,
            active: true,
            channels_joined: 1,
            away_msg: None,
            quit_msg: None,
            invisible: false,
        };

        client_repository.add_client(client1.clone());
        client_repository.add_client(client2.clone());
        client_repository.add_client(client3.clone());
        client_repository.add_client(client4);

        let mut channel1 = Channel::new(
            "#channel1".to_string(),
            &client1,
            Some("testKey".to_string()),
        );
        channel1.add_client(&client2);
        channel1.add_client(&client3);
        channel1.add_oper("user2".to_string());
        channel1.update_mode('+', 'l', Some("20".to_string())); //20 people limit
        channel1.update_mode('+', 't', Some("20".to_string())); //20 people limit
        channel1.update_mode('+', 'p', None); //private
        channel1.update_mode('+', 'b', Some("peter".to_string())); //bankmask
        channel1.update_mode('+', 'v', Some("user3".to_string())); //talking permission
        channel1.set_topic(Some("test-topic".to_string()), "user1".to_string()); //topic

        channel_repository.add_channel(channel1);

        let client_repository: SharedClientRepo =
            Arc::new(RwLock::new(Box::new(client_repository)));
        let channel_repository: SharedChannelRepo =
            Arc::new(RwLock::new(Box::new(channel_repository)));
        let connection_repository: SharedConnectionRepo =
            Arc::new(RwLock::new(Box::new(connection_repository)));
        let server_repository: SharedServerRepo =
            Arc::new(RwLock::new(Box::new(server_repository)));

        let server = Server {
            addresses: vec![String::from("0.0.0.0")],
            clients: client_repository,
            channels: channel_repository,
            connections: connection_repository,
            servers_connected: server_repository,
            num_of_workers: 4,
            password_to_connect: None,
            server_principal: None,
            servername: String::from("TestServer"),
            name_server_principal: None,
        };

        let records = server.get_all_records();

        println!("RECORDS");
        for r in records.clone() {
            println!("{r}");
        }
        println!("END OF RECORDS");

        //User Online
        assert!(records
            .contains(&":user1 USER USER1 123.456.789.100 TestServer :John Backus\n".to_string()));
        assert!(records
            .contains(&":user3 USER USER3 123.456.400.100 TestServer2 :Peter Pan\n".to_string()));
        assert!(records
            .contains(&":user4 USER USER4 123.456.333.100 TestServer :Mary Hill\n".to_string()));
        assert!(records.contains(
            &":user2 USER USER2 123.456.789.102 TestServer :John Travolta\n".to_string()
        ));

        //Channels
        assert!(records.contains(&":user1 JOIN #channel1 testKey\n".to_string()));
        assert!(records.contains(&":user2 JOIN #channel1 testKey\n".to_string()));
        assert!(records.contains(&":user3 JOIN #channel1 testKey\n".to_string()));

        //User Modes
        assert!(records.contains(&":user3 AWAY :Out for lunch\n".to_string()));
        assert!(records.contains(&":user2 MODE user2 +i\n".to_string()));
        assert!(records.contains(&":user4 MODE user4 +o\n".to_string()));

        //Channel Topic
        assert!(records.contains(&":user1 TOPIC #channel1 :test-topic\n".to_string()));

        //Channels Modes
        assert!(records.contains(&"MODE #channel1 +o user1\n".to_string()));
        assert!(records.contains(&"MODE #channel1 +o user2\n".to_string()));
        assert!(records.contains(&"MODE #channel1 +pt\n".to_string()));
        assert!(records.contains(&"MODE #channel1 +l 20\n".to_string()));
        assert!(records.contains(&"MODE #channel1 +b peter\n".to_string()));
        assert!(records.contains(&"MODE #channel1 +v user3\n".to_string()));
    }
}
