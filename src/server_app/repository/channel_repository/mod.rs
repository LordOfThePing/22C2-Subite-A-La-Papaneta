use crate::server_app::biblical_error::BiblicalError;
use crate::server_app::channel::Channel;
use std::vec::IntoIter;

pub type ThreadSafeChanRepo = dyn ChannelRepository + Send + Sync;

pub mod channel_map;

pub trait ChannelRepository {
    fn add_channel(&mut self, new_channel: Channel) -> usize;
    fn get_channel_by_id(&self, id: usize) -> Result<&Channel, BiblicalError>;
    fn get_channel_by_name(&self, name: String) -> Result<&Channel, BiblicalError>;
    fn get_channel_mut_by_name(&mut self, name: String) -> Result<&mut Channel, BiblicalError>;
    fn get_channel_mut_by_id(&mut self, id: usize) -> Result<&mut Channel, BiblicalError>;
    fn as_iter(&self) -> Box<IntoIter<&Channel>>;
    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut Channel>>;
    fn remove(&mut self, channel: &mut Channel) -> Result<(), BiblicalError>;
    fn remove_by_id(&mut self, id: usize) -> Result<(), BiblicalError>;
    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError>;
    fn get_size(&self) -> usize;
    fn is_empty(&self) -> bool;
}
