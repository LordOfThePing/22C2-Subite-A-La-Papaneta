use std::vec::IntoIter;

use crate::server_app::biblical_error::*;
use crate::server_app::connection_info::ConnectionInfo;

pub type ThreadSafeConnectionRepo = dyn ConnectionRepository + Send + Sync;

pub mod connection_vector;
pub mod connection_map;

pub trait ConnectionRepository {
    fn add_connection(&mut self, new_connection: ConnectionInfo) -> usize;
    fn get_connection_mut_by_id(&mut self, id: usize)
        -> Result<&mut ConnectionInfo, BiblicalError>;
    fn get_connection_by_id(&self, id: usize) -> Result<&ConnectionInfo, BiblicalError>;
    fn remove_by_id(&mut self, id: usize) -> Result<(), BiblicalError>;
    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError>;
    fn as_iter(&self) -> Box<IntoIter<&ConnectionInfo>>;
    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut ConnectionInfo>>;
}
