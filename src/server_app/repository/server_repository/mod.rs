use std::vec::IntoIter;

use crate::server_app::biblical_error::*;
use crate::server_app::server_info::ServerInfo;

pub type ThreadSafeServerRepo = dyn ServerRepository + Send + Sync;

pub mod server_map;

pub trait ServerRepository {
    fn add_server(&mut self, new_server: ServerInfo) -> usize;
    fn get_server_mut_by_id(&mut self, id: usize) -> Result<&mut ServerInfo, BiblicalError>;
    fn get_server_by_id(&self, id: usize) -> Result<&ServerInfo, BiblicalError>;
    fn get_server_mut_by_name(&mut self, name: String) -> Result<&mut ServerInfo, BiblicalError>;
    fn get_server_by_name(&self, name: String) -> Result<&ServerInfo, BiblicalError>;
    fn remove_by_id(&mut self, id: usize, reason: String) -> Result<(), BiblicalError>;
    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError>;
    fn as_iter(&self) -> Box<IntoIter<&ServerInfo>>;
    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut ServerInfo>>;
}
