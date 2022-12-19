use super::ConnectionRepository;
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use crate::server_app::connection_info::ConnectionInfo;
use std::collections::HashMap;

pub struct ConnectionMap {
    next_id: usize,
    connections: HashMap<usize, ConnectionInfo>,
}

pub fn new() -> ConnectionMap {
    ConnectionMap {
        next_id: 1,
        connections: HashMap::new(),
    }
}

impl ConnectionRepository for ConnectionMap {
    fn add_connection(&mut self, new_connection: ConnectionInfo) -> usize {
        let id = self.next_id;
        self.connections.insert(id, new_connection);
        self.next_id += 1;
        id
    }

    fn get_connection_mut_by_id(
        &mut self,
        id: usize,
    ) -> Result<&mut ConnectionInfo, BiblicalError> {
        match self.connections.get_mut(&id) {
            None => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(connection) => Ok(connection),
        }
    }

    fn get_connection_by_id(&self, id: usize) -> Result<&ConnectionInfo, BiblicalError> {
        match self.connections.get(&id) {
            None => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(connection) => Ok(connection),
        }
    }

    fn remove_by_id(&mut self, id: usize) -> Result<(), BiblicalError> {
        match self.connections.contains_key(&id) {
            true => {
                self.connections.remove(&id);
                Ok(())
            }

            false => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
        }
    }

    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError> {
        let mut id = 0;
        for (k, v) in self.connections.iter() {
            if v.con_name == Some(name.clone()) {
                id = *k;
                break;
            }
        }

        if id != 0 {
            self.connections.remove(&id);
            //Debug
            println!("Connection Removed from repo");
            Ok(())
        } else {
            let comment = format!("No connection with name {name} in repository");
            Err(BE::new(CustomError {}, &comment))
        }
    }

    fn as_iter(&self) -> Box<std::vec::IntoIter<&ConnectionInfo>> {
        let mut vec = vec![];

        for (_id, connection) in self.connections.iter() {
            vec.push(connection);
        }
        Box::new(vec.into_iter())
    }

    fn as_iter_mut(&mut self) -> Box<std::vec::IntoIter<&mut ConnectionInfo>> {
        let mut vec = vec![];

        for (_id, connection) in self.connections.iter_mut() {
            vec.push(connection);
        }
        Box::new(vec.into_iter())
    }
}
