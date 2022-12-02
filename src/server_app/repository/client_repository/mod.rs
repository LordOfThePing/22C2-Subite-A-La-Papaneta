use crate::server_app::biblical_error::*;
use crate::server_app::client_info::ClientInfo;
pub type ThreadSafeClientRepo = dyn ClientRepository + Send + Sync;

pub mod client_vector;

pub trait ClientRepository {
    fn get_size(&self) -> u32; 
    fn add_client(&mut self, new_client: ClientInfo) -> usize;
    fn get_client_mut_by_id(&mut self, id: usize) -> Result<&mut ClientInfo, BiblicalError>;
    fn get_client_by_id(&self, id: usize) -> Result<&ClientInfo, BiblicalError>;
    fn get_client_by_nickname(&self, nickname: String) -> Result<&ClientInfo, BiblicalError>;
    fn get_client_mut_by_nickname(
        &mut self,
        nickname: String,
    ) -> Result<&mut ClientInfo, BiblicalError>;
    fn remove_by_id(&mut self, id: usize, reason: String) -> Result<(), BiblicalError>;
    fn set_max_channels_per_user(&mut self, max: u32);
    fn get_max_channels_per_user(&self) -> u32;
    fn as_iter(&self) -> Box<dyn Iterator<Item = ClientInfo>>;
}
