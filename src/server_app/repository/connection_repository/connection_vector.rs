/*use crate::server_app::{
    biblical_error::{BiblicalError, BiblicalError as BE, CustomError},
    connection_info::ConnectionInfo,
};

use super::ConnectionRepository;

pub struct ConnectionVector {
    connections: Vec<ConnectionInfo>,
}

pub fn new() -> ConnectionVector {
    ConnectionVector {
        connections: vec![],
    }
}

impl ConnectionRepository for ConnectionVector {
    fn add_connection(&mut self, new_connection: ConnectionInfo) -> usize {
        self.connections.push(new_connection);
        self.connections.len()
    }

    fn get_connection_mut_by_id(
        &mut self,
        id: usize,
    ) -> Result<&mut ConnectionInfo, BiblicalError> {
        match self.connections.get_mut(id - 1) {
            None => {
                let comment = format!("No connection with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(connection) => Ok(connection),
        }
    }

    fn get_connection_by_id(&self, id: usize) -> Result<&ConnectionInfo, BiblicalError> {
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
    fn as_iter(&self) -> Box<dyn Iterator<Item = ConnectionInfo>> {
        Box::new(self.connections.clone().into_iter())
    }
}
*/
