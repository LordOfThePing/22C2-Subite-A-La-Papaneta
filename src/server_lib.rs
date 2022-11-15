use std::io::{Error, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::thread::JoinHandle;

use crate::{bnfparser};
use crate::channel::{is_channel, Channel};
use crate::client_handler::ClientHandler;
use crate::client_info::ClientInfo;
use crate::client_repository::{ClientRepository};
use crate::command::command_result::{self as cr, CommandResult};
use crate::default_client_handler::DefaultClientHandler;
use crate::thread_pool::ThreadPool;

pub struct Server {
    pub addresses: Vec<String>,
    pub clients: Arc<RwLock<Box<dyn ClientRepository + Send + Sync>>>,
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
                let (sender_sv, receiver_client): (
                    Sender<Vec<CommandResult>>,
                    Receiver<Vec<CommandResult>>,
                ) = mpsc::channel();

                //Add new Client To Repository
                let new_client =
                    ClientInfo::new(Arc::new(new_stream.try_clone().unwrap()), sender_sv);
                let client_id = client_repository.write().unwrap().add_client(new_client);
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

    pub fn run(self) -> std::io::Result<()> {
        //Crea el server en la adress pasada por parametro
        let client_repository = self.clients.clone();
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
            let server_aux = Arc::clone(&server);
            let client_repo_aux = Arc::clone(&client_repository);
            pool.execute(move || {
                let command_obj = bnfparser::parse(cmd.clone());
                let results = match command_obj {
                    Ok(mut cmd) => cmd.set_client(client_id).execute(Arc::clone(&server_aux), Arc::clone(&client_repo_aux)),
                    Err(parsing_error) => vec![parsing_error],
                };

                //If command type was QUIT, don't send result back to client
                if let Some(res) = results.get(0) {
                    if res.is_quit() {
                        println!("[SERVER] A client has quit");
                        return ();
                    }
                }

                let sender_client = client_repo_aux
                    .read()
                    .unwrap()
                    .get_client_by_id(client_id)
                    .unwrap()
                    .sender_client
                    .lock()
                    .unwrap()
                    .clone();

                match sender_client.send(results) {
                    Ok(_) => {}
                    Err(_) => {
                        println!("[SERVER] Connection error with Client {client_id}");
                        server_aux
                            .lock()
                            .unwrap()
                            .quit_user(client_id as usize, "Connection Error".to_string());
                        return ();
                    }
                }
            });
        }
        Ok(())
    }

    pub fn set_client_password(
        &mut self,
        client_id: i32,
        password: Option<String>,
    ) -> Vec<CommandResult> {
        let mut clients = self.clients.write().unwrap();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        client.set_password(password);
        vec![cr::ok()]
    }

    pub fn set_client_nickname(
        &mut self,
        client_id: i32,
        desired_nickname: String,
    ) -> Vec<CommandResult> {
        let mut clients = self.clients.write().unwrap();
        let nickname_available = clients
            .get_client_by_nickname(desired_nickname.clone())
            .is_none();
        let client = clients.get_client_mut_by_id(client_id).unwrap();
        if client.get_password().is_some() {
            if nickname_available {
                client.set_nickname(Some(desired_nickname));
                vec![cr::ok()]
            } else {
                let conflicting_client = clients
                    .get_client_mut_by_nickname(desired_nickname.clone())
                    .unwrap();
                conflicting_client.set_nickname(None);
                vec![cr::err_nickcollision(desired_nickname)]
            }
        } else {
            vec![cr::err_nopassword()]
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
    ) -> Vec<CommandResult> {
        let mut clients = self.clients.write().unwrap();
        let client = clients.get_client_by_id(client_id as i32);

        if client.is_none() {
            return vec![cr::err_noclient()];
        }
        if client.unwrap().get_password().is_none() {
            return vec![cr::err_nopassword()];
        } else if client.unwrap().get_nickname().is_none() {
            return vec![cr::err_nonickname()];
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
            .get_client_mut_by_id((client_id) as i32)
            .unwrap();
        c.set_username(username, hostname, servername, realname);

        vec![cr::ok()]
    }

    pub fn send_message_to_receivers(
        &mut self,
        receivers: Vec<String>,
        message: String,
        sender_id: i32,
    ) -> Vec<CommandResult> {
        let mut results = vec![];
        for receiver in receivers {
            //El receiver podria ser un channel o un generico, se haria el match del receiver aca.
            let nickname = self
                .clients
                .read()
                .unwrap()
                .get_client_by_id(sender_id)
                .unwrap()
                .get_nickname()
                .unwrap()
                .clone();

            if is_channel(receiver.clone()) {
                results.push(self.handle_message_to_channel(receiver, message.clone(), nickname));
            } else {
                results.push(self.handle_message_to_client(
                    receiver,
                    message.clone(),
                    nickname,
                    None,
                ));
            }
        }
        results
    }

    fn handle_message_to_channel(
        &mut self,
        channel_name: String,
        message: String,
        sender: String,
    ) -> CommandResult {
        match self.channels.iter().find(|ch| ch.name == channel_name) {
            None => cr::err_nosuchnick(channel_name.clone()),
            Some(channel) => {
                if !channel.user_in_channel(sender.clone()) {
                    return cr::err_cannotsendtochan(channel_name.clone());
                    //results.push(cr::err_cannotsendtochan(channel_name.clone()));
                }
                for user in &channel.clients {
                    if user.get_nickname().unwrap() != sender {
                        self.handle_message_to_client(
                            user.clone().nickname.unwrap(),
                            message.clone(),
                            sender.clone(),
                            Some(channel_name.clone()),
                        );
                    }
                }
                cr::ok()
            }
        }
    }

    fn handle_message_to_client(
        &self,
        client_nickname: String,
        message: String,
        sender_nickname: String,
        channel_name: Option<String>,
    ) -> CommandResult {
        let mut clients = self.clients.write().unwrap();
        match clients.get_client_mut_by_nickname(client_nickname.clone()) {
            None => cr::err_nosuchnick(client_nickname),
            Some(client) => {
                if client.active {
                    match self.send_message_to_client(
                        client,
                        message,
                        sender_nickname,
                        channel_name,
                    ) {
                        Ok(_) => cr::ok(),
                        Err(_) => cr::err_nonickname(),
                    }
                } else {
                    cr::err_nosuchnick(client_nickname)
                }
            }
        }
    }

    pub fn send_message_to_client(
        &self,
        client: &mut ClientInfo,
        msg: String,
        sender_nickname: String,
        channel_name: Option<String>,
    ) -> Result<(), Error> {
        let mut client_stream = client.stream.try_clone()?;
        let text = match channel_name {
            None => format!("{sender_nickname}: {msg}\n"),
            Some(ch) => format!("{sender_nickname} (via {}): {msg}\n", ch),
        };
        client_stream.write_all(text.as_bytes())
    }

    pub fn add_client_to_channel(
        &mut self,
        channel_name: String,
        key: Option<String>,
        client_id: i32,
    ) -> Vec<CommandResult> {
        let client = self
            .clients
            .read()
            .unwrap()
            .get_client_by_id(client_id)
            .unwrap()
            .clone();

        for channel in &mut self.channels {
            if channel_name == channel.name {
                let aux = channel.join_client(client.clone(), key.clone());
                if aux == cr::ok() {
                    return vec![channel.show_topic(), channel.list_nicknames()];
                } else {
                    return vec![aux];
                }
            }
        }
        //if channel doesn't exist, create it
        let mut new_channel = Channel::new(channel_name.clone(), client.clone(), key.clone());
        let results = vec![new_channel.show_topic(), new_channel.list_nicknames()];
        self.channels.push(new_channel);
        results
    }

    pub fn remove_client_from_channel(
        &mut self,
        channel_name: String,
        client_id: i32,
    ) -> CommandResult {
        let client = self
            .clients
            .read()
            .unwrap()
            .get_client_by_id(client_id)
            .unwrap()
            .clone();
        for channel in &mut self.channels {
            if channel.name == channel_name {
                let result = channel.part_client(&client);
                if channel.is_empty() {
                    //delete channel
                    if let Some(pos) = self.channels.iter().position(|c| c.name == channel_name) {
                        self.channels.swap_remove(pos);
                    }
                }
                return result;
            }
        }
        cr::err_nosuchchannel(channel_name)
        //CommandResult::Error("Channel ".to_string() + &channel_name + " doesn't exist\n")
    }

    pub fn select_channel_names(&mut self, channels: Option<Vec<String>>) -> Vec<String> {
        match channels {
            Some(l) => l,
            None => {
                let mut channels_to_display = Vec::with_capacity(self.channels.len());
                for ch in &self.channels {
                    channels_to_display.push(ch.name.clone());
                }
                channels_to_display
            }
        }
    }

    pub fn list_nicknames_channel(&mut self, channel_name: String) -> Option<CommandResult> {
        for channel in &mut self.channels {
            if channel.name == channel_name {
                //check for visibility here: Channel names
                //    which they can see are those which aren't private (+p) or secret (+s)
                //    or those which they are actually on. If not visible return None
                return Some(channel.list_nicknames());
            }
        }
        None
    }

    pub fn show_names(&mut self, channels: Option<Vec<String>>) -> Vec<CommandResult> {
        let mut results = vec![];
        let display_channelless_users = if channels.is_none() { true } else { false };
        let channels_to_display = self.select_channel_names(channels);

        for channel in channels_to_display {
            let channelaux = channel.clone();
            match self.list_nicknames_channel(channel) {
                Some(result) => results.push(result),
                None => {}
            }
            results.push(cr::rpl_endofnames(channelaux));
        }

        if display_channelless_users {
            results.extend(self.list_channelless_nicknames());
            //If no <channel> parameter is given, [...] At the end of this list, a list of users who
            //    are visible but either not on any channel or not on a visible channel
            //    are listed as being on `channel' "*".
        }

        results
    }

    pub fn list_channelless_nicknames(&mut self) -> Vec<CommandResult> {
        let mut channellesnicknames = vec![];
        for client in self.clients.read().unwrap().as_iter() {
            if !client.is_valid() {
                continue;
            }
            let nickname = client.get_nickname().unwrap();
            let mut is_channelless = true;
            for channel in &self.channels {
                if channel.user_in_channel(nickname.clone()) {
                    is_channelless = false;
                }
            }
            if is_channelless {
                channellesnicknames.push(nickname.clone())
            }
        }
        vec![
            cr::rpl_namreply("*".to_string(), channellesnicknames),
            cr::rpl_endofnames("*".to_string()),
        ]
    }

    pub fn list_channels(&mut self, channels: Option<Vec<String>>) -> Vec<CommandResult> {
        let mut results = vec![cr::rpl_liststart()];
        let channels_to_display = self.select_channel_names(channels);
        for channel in channels_to_display {
            match self.display_channel(channel) {
                Some(result) => results.push(result),
                None => {}
            }
        }
        results.push(cr::rpl_listend());
        results
    }

    pub fn display_channel(&mut self, channel_name: String) -> Option<CommandResult> {
        for channel in &mut self.channels {
            if channel.name == channel_name {
                return Some(channel.list());
            }
        }
        None
    }

    pub fn set_operator(&mut self, client_id: usize, user: String, pass: String) -> CommandResult {
        let clients = self.clients.read().unwrap();
        let client = clients.get_client_by_id(client_id as i32);

        if client.is_none() {
            return cr::err_noclient();
        }

        let tuser = client.unwrap().get_username();
        let tpass = client.unwrap().get_password();
        if tpass.is_none() {
            return cr::err_nopassword();
        } else if client.unwrap().get_nickname().is_none() {
            return cr::err_nonickname();
        } else if tuser.is_none() {
            return cr::err_noclient();
        }

        if tuser.unwrap() != user || tpass.unwrap() != pass {
            return cr::err_passwdmismatch();
        }
        drop(client);

        match self
            .clients
            .write()
            .unwrap()
            .get_client_mut_by_id((client_id - 1) as i32)
        {
            Some(cl) => {
                cl.set_operator();
                cr::ok()
            }
            None => cr::err_noclient(),
        }
    }

    pub fn quit_user(&mut self, client_id: usize, reason: String) -> CommandResult {
        let mut channel_names = vec![];

        for channel in &mut self.channels {
            channel_names.push(channel.name.clone());
        }
        for channel_name in channel_names {
            self.remove_client_from_channel(channel_name, client_id as i32);
        }

        let mut clients = self.clients.write().unwrap();
        clients.remove_by_id(client_id as i32, reason).unwrap();
        cr::end_connection()
    }

    pub fn who_command(
        &mut self,
        client_id: usize,
        matchname: Option<String>,
        oper: bool,
    ) -> Vec<CommandResult> {
        let mut nicknames: Vec<String> = Vec::new();
        match matchname {
            Some(m) => {
                let filter = !(m == "*" || m == "0");
                let clients = self.clients.read().unwrap();
                let sender = clients
                    .get_client_by_id(client_id as i32)
                    .unwrap()
                    .get_nickname()
                    .unwrap();

                for mut client in clients.as_iter() {
                    if !client.is_valid() || sender == client.get_nickname().unwrap() {
                        continue;
                    }

                    let nickname = client.get_nickname().unwrap();
                    let oper_filter = (client.is_operator() && oper) || !oper;
                    if (filter && nickname.contains(&m) && oper_filter) || (!filter && oper_filter)
                    {
                        nicknames.push(nickname.clone());
                    }
                }
                let mut vec = vec![];
                for nickname in nicknames {
                    vec.push(cr::rpl_whoreply(nickname))
                }
                vec.push(cr::rpl_endofwho());
                vec
            }
            None => {
                let clients = self.clients.read().unwrap();
                let sender = clients
                    .get_client_by_id(client_id as i32)
                    .unwrap()
                    .get_nickname()
                    .unwrap();
                for client in clients.as_iter() {
                    if !client.is_valid() || sender == client.get_nickname().unwrap() {
                        continue;
                    }
                    let nickname = client.get_nickname().unwrap();
                    nicknames.push(nickname.clone());
                }
                let mut vec = vec![];
                for nickname in nicknames {
                    vec.push(cr::rpl_whoreply(nickname))
                }
                vec.push(cr::rpl_endofwho());
                vec
            }
        }
    }

    pub fn who_is_command(
        &mut self,
        client_id: usize,
        matchnames: Vec<String>,
        _server: Option<String>,
    ) -> Vec<CommandResult> {
        let mut userinfo: Vec<String> = Vec::new();
        let mut vec = vec![];
        for matchname in matchnames {
            let clients = self.clients.read().unwrap();
            let sender = clients
                .get_client_by_id(client_id as i32)
                .unwrap()
                .get_nickname()
                .unwrap();

            for client in clients.as_iter() {
                if !client.is_valid() || sender == client.get_nickname().unwrap() || !client.has_info() 
                    {continue;}

                let nickname = client.get_nickname().unwrap();
                let uinfo = client.get_username_info().clone();
                if nickname.contains(&matchname) && !userinfo.contains(&uinfo){
                    userinfo.push(uinfo);
                }
            }
        }
        if userinfo.is_empty() {
            vec.push(cr::rpl_whoisreply("No matches found".to_string()));
        }
        for uinfo in userinfo {
            vec.push(cr::rpl_whoisreply(uinfo))
        }
        vec.push(cr::rpl_endofwhois());
        vec
    }
}
