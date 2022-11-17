use std::vec::IntoIter;
use crate::server_app::channel::Channel; 

pub type ThreadSafeChanRepo = dyn ChannelRepository + Send + Sync;

pub mod channel_map;
pub trait ChannelRepository {
    fn add_channel(&mut self, new_channel: Channel) -> usize;
    fn get_channel_by_id(&self, id: usize) -> Option<&Channel>;
    fn get_channel_by_name(&self, name: String) -> Option<&Channel>;
    fn get_channel_mut_by_name(&mut self, name: String) -> Option<&mut Channel>;
    fn get_channel_mut_by_id(&mut self, id: usize) -> Option<&mut Channel>;
    fn as_iter(&self) -> Box<IntoIter<&Channel>>;
    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut Channel>>;
    fn remove(&mut self, channel: &mut Channel) -> Result<(), ()>;
    fn remove_by_id(&mut self, id: usize) -> Result<(), ()>;
    fn remove_by_name(&mut self, name: String) -> Result<(), ()>;
    fn len(&self) -> usize;
}

