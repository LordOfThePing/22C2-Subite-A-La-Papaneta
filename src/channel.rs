use std::sync::{Arc, Mutex};
use crate::client_info::ClientInfo;
use crate::command::CommandResult;
use crate::server_lib::Server;

pub struct Channel {
    pub name: String,
    pub clients: Vec<ClientInfo>,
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
            self.add_client(user)
        }
        else {
            return CommandResult::Error("Invalid Credentials for Channel ".to_string() + &self.name + "\n")
        }
    }

    pub fn validate(&self, key: Option<String>) -> bool {
        //check if user in ban-list

        //check if invited if mode is invite-only

        //check key -> DONE
        key == self.key
    }

    pub fn add_client (&mut self, client: ClientInfo) -> CommandResult {
        match self.clients.iter().find(|x| x.nickname == client.nickname) {
            Some(_c) => {
                CommandResult::Error("User ".to_string() + &client.nickname.unwrap().clone() + " already in channel " + &self.name + "\n")
            }
            None => {
                self.clients.push(client.clone());
                CommandResult::Success("Channel ".to_string() + &self.name + " joined succesfully\n")
            }
        }
    }

    pub fn part_client (&mut self, client: ClientInfo) -> CommandResult {
        //self.clients.swap_remove(self.clients.iter().position(|&c| c == client).unwrap());
        if let Some(pos) = self.clients.iter().position(|c| c.nickname == client.nickname) {
            self.clients.swap_remove(pos);
            CommandResult::Success("Channel ".to_string() + &self.name + " abandoned successfully\n")
        } else {
            CommandResult::Error("User ".to_string() + &client.nickname.unwrap() + " not in Channel " + &self.name + "\n")
        }
    }

    pub fn user_in_channel (&self, nickname: String) -> bool {
        for user in &self.clients {
            if user.get_nickname().unwrap() == nickname {
                return true
            }
        }
        false
    }

    pub fn is_empty (&self) -> bool{
        self.clients.is_empty()
    }

}

pub fn is_channel(name: String) -> bool {
    if name.starts_with('#') || name.starts_with('&') {
        true
    }
    else {
        false
    }
}

