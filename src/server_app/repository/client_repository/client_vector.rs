use std::vec::IntoIter;

use crate::server_app::{
    biblical_error::{BiblicalError, BiblicalError as BE, CustomError},
    client_info::ClientInfo,
};

use super::ClientRepository;

pub struct ClientVector {
    clients: Vec<ClientInfo>,
    max_channels_per_client: u32,
    size: u32,
}

pub fn new() -> ClientVector {
    ClientVector {
        clients: vec![],
        max_channels_per_client: 10,
        size: 0,
    }
}

impl ClientRepository for ClientVector {
    fn add_client(&mut self, new_client: ClientInfo) -> usize {
        self.clients.push(new_client);
        self.size += 1;
        self.clients.len()
    }

    fn get_client_mut_by_id(&mut self, id: usize) -> Result<&mut ClientInfo, BiblicalError> {
        match self.clients.get_mut(id - 1) {
            None => {
                let comment = format!("No client with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(client) => Ok(client),
        }
    }

    fn get_client_by_id(&self, id: usize) -> Result<&ClientInfo, BiblicalError> {
        if id == 0 {
            let comment = format!("No client with id {id} in repository");
            Err(BE::new(CustomError {}, &comment))
        } else {
            match self.clients.get(id - 1) {
                None => {
                    let comment = format!("No client with id {id} in repository");
                    Err(BE::new(CustomError {}, &comment))
                }
                Some(client) => Ok(client),
            }
        }
    }

    fn get_client_by_nickname(&self, nickname: String) -> Result<&ClientInfo, BiblicalError> {
        match self
            .clients
            .iter()
            .find(|&client| client.get_nickname() == Some(nickname.clone()))
        {
            None => {
                let comment = format!("No client with nickname {nickname} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(client) => Ok(client),
        }
    }

    fn get_client_mut_by_nickname(
        &mut self,
        nickname: String,
    ) -> Result<&mut ClientInfo, BiblicalError> {
        match self
            .clients
            .iter_mut()
            .find(|client| client.get_nickname() == Some(nickname.clone()) && client.active)
        {
            None => {
                let comment = format!("No client with nickname {nickname} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(client) => Ok(client),
        }
    }

    fn remove_by_id(&mut self, id: usize, reason: String) -> Result<(), BiblicalError> {
        println!("REMOVING BY ID");
        let client = self.get_client_mut_by_id(id)?;
        client.set_quit_msg(reason);
        client.soft_delete();
        if self.size > 0 {
            self.size -= 1;
        }
        Ok(())
    }

    fn remove_by_nickname(
        &mut self,
        nickname: String,
        reason: String,
    ) -> Result<(), BiblicalError> {
        println!("REMOVING BY NICK");
        let mut id: i32 = -1;

        for i in 1..(self.clients.len() + 1) {
            if let Ok(client) = self.get_client_by_id(i) {
                if (client.get_nickname()) == Some(nickname.clone()) && client.active {
                    id = i as i32;
                    break;
                }
            }
        }
        if id > 0 {
            self.remove_by_id(id as usize, reason)?;
        }
        Ok(())
    }

    fn set_max_channels_per_user(&mut self, max: u32) {
        self.max_channels_per_client = max;
    }
    fn get_max_channels_per_user(&self) -> u32 {
        self.max_channels_per_client
    }

    fn as_iter(&self) -> Box<std::vec::IntoIter<&ClientInfo>> {
        let mut vec = vec![];
        for client in self.clients.iter().filter(|client| client.active) {
            vec.push(client);
        }
        Box::new(vec.into_iter())
    }

    fn get_size(&self) -> u32 {
        self.size
    }

    fn get_clients_by_servername(&self, servername: String) -> Box<IntoIter<&ClientInfo>> {
        let mut matching = vec![];
        for client in self
            .clients
            .iter()
            .filter(|c| c.active && c.servername == Some(servername.clone()))
        {
            matching.push(client);
        }
        Box::new(matching.into_iter())
    }

    fn get_mut_clients_by_servername(
        &mut self,
        servername: String,
    ) -> Box<IntoIter<&mut ClientInfo>> {
        let mut matching = vec![];
        for client in self
            .clients
            .iter_mut()
            .filter(|c| c.active && c.servername == Some(servername.clone()))
        {
            matching.push(client);
        }
        Box::new(matching.into_iter())
    }

    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut ClientInfo>> {
        let mut vec = vec![];
        for client in self.clients.iter_mut().filter(|client| client.active) {
            vec.push(client);
        }
        Box::new(vec.into_iter())
    }

    fn get_active_client_by_nickname(
        &self,
        nickname: String,
    ) -> Result<&ClientInfo, BiblicalError> {
        match self
            .clients
            .iter()
            .find(|&client| client.get_nickname() == Some(nickname.clone()) && client.active)
        {
            None => {
                let comment = format!("No active client with nickname {nickname} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(client) => Ok(client),
        }
    }
}

/*
#[test]
pub fn add_client_works() {
    let mut c = ClientInfo::new();
    c.set_nickname(Some("Juan".to_string()));
    let mut cv = new();
    assert!(cv.clients.len() == 0);
    let _id = cv.add_client(c);
    assert!(cv.clients.len() == 1);
}
#[test]
pub fn get_client_by_id_works() {
    let mut c = ClientInfo::new();
    c.set_nickname(Some("Juan".to_string()));
    let mut cv = new();
    let id = cv.add_client(c);
    assert!(cv.get_client_by_id(id).is_some())
}
*/
