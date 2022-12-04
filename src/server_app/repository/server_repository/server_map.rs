use std::collections::HashMap;
use std::vec::IntoIter;

use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use crate::server_app::repository::server_repository::ServerRepository;
use crate::server_app::server_info::ServerInfo;

pub struct ServerMap {
    next_id: usize,
    servers: HashMap<usize, ServerInfo>,
}

pub fn new() -> ServerMap {
    ServerMap {
        next_id: 1,
        servers: HashMap::new(),
    }
}

impl ServerRepository for ServerMap {
    fn add_server(&mut self, new_connection: ServerInfo) -> usize {
        let id = self.next_id;
        self.servers.insert(id, new_connection);
        self.next_id +=1;
        id
    }

    fn get_server_mut_by_id(&mut self, id: usize) -> Result<&mut ServerInfo, BiblicalError> {
        match self.servers.get_mut(&id) {
            None => {
                let comment = format!("No server with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(server) => Ok(server),
        }
    }

    fn get_server_by_id(&self, id: usize) -> Result<&ServerInfo, BiblicalError> {
        match self.servers.get(&id) {
            None => {
                let comment = format!("No server with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(server) => Ok(server),
        }
    }

    fn remove_by_id(&mut self, id: usize, _reason: String) -> Result<(), BiblicalError> {
        match self.servers.contains_key(&id) {
            true => {
                self.servers.remove(&id);
                Ok(())
            }

            false => {
                let comment = format!("No server with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
        }
    }
    fn as_iter(&self) -> Box<IntoIter<&ServerInfo>> {
        let mut vec = vec![];

        for (_id, server) in self.servers.iter() {
            vec.push(server);
        }
        Box::new(vec.into_iter())
    }

    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut ServerInfo>> {
        let mut vec = vec![];

        for (_id, server) in self.servers.iter_mut() {
            vec.push(server);
        }
        Box::new(vec.into_iter())
    }

    fn get_server_by_name(&self, name: String) -> Result<&ServerInfo, BiblicalError> {
        for (_k, v) in self.servers.iter() {
            if v.server_name == name {
                return Ok(v);
            }
        }
        let comment = format!("No server with name {name} in repository");
        Err(BE::new(CustomError {}, &comment))
    }

    fn get_server_mut_by_name(&mut self, name: String) -> Result<&mut ServerInfo, BiblicalError> {
        for (_k, v) in self.servers.iter_mut() {
            if v.server_name == name {
                return Ok(v);
            }
        }
        let comment = format!("No server with name {name} in repository");
        Err(BE::new(CustomError {}, &comment))
    }


    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError> {
        let mut id = 0;
        for (k, v) in self.servers.iter() {
            if v.server_name == name {
                id = *k;
                break;
            }
        }

        if id != 0 {
            self.servers.remove(&id);
            //Debug
            println!("Server Removed from repo");
            Ok(())
        } else {
            let comment = format!("No server with name {name} in repository");
            Err(BE::new(CustomError {}, &comment))
        }
    }
}
