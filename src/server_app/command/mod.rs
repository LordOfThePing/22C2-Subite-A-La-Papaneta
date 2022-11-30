//use crate::channel::Channel;
use super::server_lib::Server;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::BiblicalError;
use crate::server_app::server_lib::{SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

pub mod join;
pub mod list;
pub mod mode;
pub mod names;
pub mod nick;
pub mod nocmd;
pub mod notice;
pub mod topic;
pub mod oper;
pub mod part;
pub mod pass;
pub mod privmsg;
pub mod quit;
pub mod user;
pub mod who;
pub mod whois;
pub mod away;

pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<usize>,
}

impl Command {
    pub fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        match &self.client_id {
            Some(c_id) => {
                self.executable
                    .execute(server, client_repository, channel_repository, *c_id)
            }
            _ => Ok(vec![cr::err_noclient()]),
        }
    }

    pub fn set_client(&mut self, client_id: usize) -> &mut Self {
        match self.client_id {
            None => self.client_id = Some(client_id),
            Some(_c) => {
                println!("Cannot replace client id\n")
            }
        }
        self
    }
}

pub trait CommandType {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError>;

    fn as_any(&self) -> &dyn Any;
}
