use std::sync::{Arc, Mutex};
use crate::client_info::ClientInfo;
use crate::command::CommandResult;
use crate::server_lib::Server;

pub struct Channel {
    pub name: String,
    clients: Vec<ClientInfo>,
    key: Option<String>,
}

impl Channel {
    pub fn new (name: String, first_user: ClientInfo, key: Option<String>) -> Channel {
        let clients = vec![first_user];
        Channel {
            name,
            clients,
            key,
        }
    }

    pub fn join_client(&mut self, user: ClientInfo, key: Option<String>) -> CommandResult{
        if self.validate(key) {
            self.add_client(user);
            return CommandResult::Success("Channel ".to_string() + &self.name + " joined succesfully\n")
        }
        else {
            return CommandResult::Success("Invalid Credentials for Channel ".to_string() + &self.name + "\n")
        }
    }

    pub fn validate(&self, key: Option<String>) -> bool {
        //check if user in ban-list
        //check if invited if mode is invite-only
        //check key -> DONE
        key == self.key
    }

    pub fn add_client (&mut self, client: ClientInfo) {
        //falta chequear que no esté ya en el canal
        self.clients.push(client);
    }

    pub fn part_client (&mut self, client: ClientInfo) {
        //self.clients.swap_remove(self.clients.iter().position(|&c| c == client).unwrap());
        if let Some(pos) = self.clients.iter().position(|c| c.nickname == client.nickname) {
            self.clients.remove(pos);
        }

    }

    pub fn is_empty (&self) -> bool{
        self.clients.is_empty()
    }

}

