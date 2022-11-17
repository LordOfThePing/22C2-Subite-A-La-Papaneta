use crate::server_app::client_info::ClientInfo; 
pub type ThreadSafeCRepo = dyn ClientRepository + Send + Sync;

pub mod client_vector;

pub trait ClientRepository {
    fn add_client(&mut self, new_client: ClientInfo) -> usize;
    fn set_password(&mut self, id: usize, password: String) -> bool;
    fn set_nickname(&mut self, id: usize, password: String) -> bool;
    fn set_username(&mut self, id: usize, username: String) -> bool;
    fn set_real_name(&mut self, id: usize, real_name: String) -> bool;
    fn get_client_mut_by_id(&mut self, id: usize) -> Option<&mut ClientInfo>;
    fn get_client_by_id(&self, id: usize) -> Option<&ClientInfo>;
    fn get_client_by_nickname(&self, nickname: String) -> Option<&ClientInfo>;
    fn get_client_mut_by_nickname(&mut self, nickname: String) -> Option<&mut ClientInfo>;
    fn as_iter_mut(&mut self) -> Box<dyn Iterator<Item = ClientInfo>>;
    fn remove_by_id(&mut self, id: usize, reason: String) -> Result<(), ()>;
    fn as_iter(&self) -> Box<dyn Iterator<Item = ClientInfo>>;
}

