use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use std::{collections::HashMap, vec::IntoIter};

use crate::server_app::channel::Channel;

use super::ChannelRepository;

pub struct ChannelMap {
    next_id: usize,
    channels: HashMap<usize, Channel>,
}

pub fn new() -> ChannelMap {
    ChannelMap {
        next_id: 1,
        channels: HashMap::new(),
    }
}

impl ChannelRepository for ChannelMap {
    fn add_channel(&mut self, new_channel: Channel) -> usize {
        let id = self.next_id;
        self.channels.insert(id, new_channel);
        self.next_id += 1;
        id
    }

    fn get_channel_mut_by_id(&mut self, id: usize) -> Result<&mut Channel, BiblicalError> {
        match self.channels.get_mut(&id) {
            None => {
                let comment = format!("No channel with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(channel) => Ok(channel),
        }
    }

    fn get_channel_by_id(&self, id: usize) -> Result<&Channel, BiblicalError> {
        match self.channels.get(&id) {
            None => {
                let comment = format!("No channel with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
            Some(channel) => Ok(channel),
        }
    }

    fn remove_by_id(&mut self, id: usize) -> Result<(), BiblicalError> {
        match self.channels.contains_key(&id) {
            true => {
                self.channels.remove(&id);
                Ok(())
            }

            false => {
                let comment = format!("No channel with id {id} in repository");
                Err(BE::new(CustomError {}, &comment))
            }
        }
    }

    fn as_iter(&self) -> Box<IntoIter<&Channel>> {
        let mut vec = vec![];

        for (_id, channel) in self.channels.iter() {
            vec.push(channel);
        }
        Box::new(vec.into_iter())
    }

    fn as_iter_mut(&mut self) -> Box<IntoIter<&mut Channel>> {
        let mut vec = vec![];

        for (_id, channel) in self.channels.iter_mut() {
            vec.push(channel);
        }
        Box::new(vec.into_iter())
    }

    fn remove(&mut self, channel: &mut Channel) -> Result<(), BiblicalError> {
        self.remove_by_name(channel.name.clone())
    }

    fn remove_by_name(&mut self, name: String) -> Result<(), BiblicalError> {
        let mut id = 0;
        for (k, v) in self.channels.iter() {
            if v.name == name {
                id = *k;
                break;
            }
        }

        if id != 0 {
            self.channels.remove(&id);
            Ok(())
        } else {
            let comment = format!("No channel with name {name} in repository");
            Err(BE::new(CustomError {}, &comment))
        }
    }

    fn get_size(&self) -> usize {
        self.channels.len()
    }

    fn get_channel_by_name(&self, name: String) -> Result<&Channel, BiblicalError> {
        for (_k, v) in self.channels.iter() {
            if v.name == name {
                return Ok(v);
            }
        }
        let comment = format!("No channel with name {name} in repository");
        Err(BE::new(CustomError {}, &comment))
    }

    fn get_channel_mut_by_name(&mut self, name: String) -> Result<&mut Channel, BiblicalError> {
        for (_k, v) in self.channels.iter_mut() {
            if v.name == name {
                return Ok(v);
            }
        }
        let comment = format!("No channel with name {name} in repository");
        Err(BE::new(CustomError {}, &comment))
    }

    fn is_empty(&self) -> bool {
        self.channels.is_empty()
    }
}
