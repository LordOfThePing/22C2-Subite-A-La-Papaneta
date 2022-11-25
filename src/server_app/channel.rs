use super::client_info::ClientInfo;
use crate::command_result::{self as cr, CommandResult};

pub struct Channel {
    pub name: String,
    pub clients: Vec<ClientInfo>,
    key: Option<String>,
    pub topic: Option<String>,
}

impl Channel {
    pub fn new(name: String, first_user: &ClientInfo, key: Option<String>) -> Channel {
        let clients = vec![first_user.clone()];
        Channel {
            name,
            clients,
            key,
            topic: None,
        }
    }

    pub fn join_client(&mut self, user: &ClientInfo, key: Option<String>) -> CommandResult {
        let llave = match self.key.clone() {
            None => "NULL".to_string(),
            Some(x) => x,
        };
        let llaveusuario = match key.clone() {
            None => "NULL".to_string(),
            Some(x) => x,
        };
        println!("{}", self.name.clone() + " " + &llave + " " + &llaveusuario);
        if self.validate(key) {
            self.add_client(user)
        } else {
            cr::err_badchannelkey(self.name.clone())
        }
    }

    pub fn validate(&self, key: Option<String>) -> bool {
        //check if user in ban-list

        //check if invited if mode is invite-only

        //check key -> DONE
        key == self.key
    }

    pub fn add_client(&mut self, client: &ClientInfo) -> CommandResult {
        match self.clients.iter().find(|x| x.nickname == client.nickname) {
            Some(_c) => {
                //     CommandResult::Error("User ".to_string() + &client.nickname.unwrap().clone() + " already in channel " + &self.name + "\n")
            }
            None => {
                self.clients.push(client.clone());
                //CommandResult::Success("Channel ".to_string() + &self.name + " joined succesfully\n")
            }
        }
        cr::ok()
    }

    pub fn part_client(&mut self, client: &ClientInfo) -> CommandResult {
        //self.clients.swap_remove(self.clients.iter().position(|&c| c == client).unwrap());
        if let Some(pos) = self
            .clients
            .iter()
            .position(|c| c.nickname == client.nickname)
        {
            self.clients.swap_remove(pos);
            cr::ok()
        } else {
            cr::err_notonchannel(self.name.clone())
        }
    }

    pub fn list_nicknames(&self) -> CommandResult {
        let mut nicknames = vec![];
        for user in &self.clients {
            if let Some(nick) = user.get_nickname() {
                nicknames.push(nick.clone());
            };
        }
        cr::rpl_namreply(self.name.clone(), nicknames)
    }

    pub fn list(&self) -> CommandResult {
        let topic = match &self.topic {
            Some(t) => t.clone(),
            None => "<<No Topic>>".to_string(),
        };
        cr::rpl_list(self.name.clone(), topic)
    }

    pub fn show_topic(&mut self) -> CommandResult {
        match &self.topic {
            None => cr::rpl_notopic(self.name.clone()),
            Some(t) => cr::rpl_topic(self.name.clone(), t.clone()),
        }
    }

    pub fn user_in_channel(&self, nickname: String) -> bool {
        for user in &self.clients {
            if let Some(nick) = user.get_nickname() {
                if nick == nickname {
                    return true;
                }
            };
        }
        false
    }

    pub fn is_empty(&self) -> bool {
        self.clients.is_empty()
    }
}

pub fn is_channel(name: String) -> bool {
    name.starts_with('#') || name.starts_with('&')
}
