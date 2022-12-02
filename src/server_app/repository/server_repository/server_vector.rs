use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use crate::server_app::repository::server_repository::ServerRepository;
use crate::server_app::server_info::ServerInfo;

pub struct ServerVector {
    connections: Vec<ServerInfo>,
}

pub fn new() -> ServerVector {
    ServerVector {
        connections: vec![],
    }
}

impl ServerRepository for ServerVector {
    fn add_server(&mut self, new_connection: ServerInfo) -> usize {
        println!("New Server");
        self.connections.push(new_connection);
        self.connections.len()
    }

    fn get_server_mut_by_id(&mut self, id: usize) -> Result<&mut ServerInfo, BiblicalError> {
        match self.connections.get_mut(id - 1) {
            None => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(connection) => Ok(connection),
        }
    }

    fn get_server_by_id(&self, id: usize) -> Result<&ServerInfo, BiblicalError> {
        match self.connections.get(id - 1) {
            None => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(connection) => Ok(connection),
        }
    }

    fn remove_by_id(&mut self, id: usize, _reason: String) -> Result<(), BiblicalError> {
        self.connections.remove(id);
        Ok(())
    }
    fn as_iter(&self) -> Box<dyn Iterator<Item = ServerInfo>> {
        Box::new(self.connections.clone().into_iter())
    }
}
