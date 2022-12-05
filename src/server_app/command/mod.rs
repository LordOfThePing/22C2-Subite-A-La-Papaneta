//! Actions performed in response to a valid command message
//use crate::channel::Channel;
use super::server_lib::Server;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::BiblicalError;
use std::fmt::Formatter;
use crate::server_app::server_lib::{
    SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};
use core::fmt::Debug; 

pub mod away;
pub mod join;
pub mod invite;
pub mod list;
pub mod mode;
pub mod names;
pub mod nick;
pub mod nocmd;
pub mod notice;
pub mod topic;
pub mod oper;
pub mod part;
pub mod kick; 
pub mod pass;
pub mod privmsg;
pub mod quit;
pub mod server;
pub mod user;
pub mod who;
pub mod whois;
pub mod squit;

/// Wrapper of an executable CommandType to validate its requester.
pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub connection_id: Option<usize>,
}
impl Command {
    pub fn server_expects_response(&self) -> bool {
        self.executable.server_expects_response()
    }

    pub fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        match &self.connection_id {
            Some(c_id) => self.executable.execute(
                server,
                connection_repository,
                client_repository,
                channel_repository,
                server_repository,
                *c_id,
            ),
            _ => Ok(vec![cr::err_noclient()]),
        }
    }

    pub fn set_connection(&mut self, connection_id: usize) -> &mut Self {
        match self.connection_id {
            None => self.connection_id = Some(connection_id),
            Some(_c) => {
                println!("Cannot replace connection id\n")
            }
        }
        self
    }


}
impl Debug for Command {
    fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

/// The executable itslef. Each defined command must implement this trait.
///
/// In response to every valid command message, an action is performed in one or more
///
/// of the repositories involved, and the server on which the command requester is connected to.
pub trait CommandType {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError>;

    fn server_expects_response(&self) -> bool;

    fn as_any(&self) -> &dyn Any;
}
