use super::CommandType;
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::server_lib::{Server, SharedChannelRepo, SharedClientRepo};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Away {
    pub message: String
}

impl CommandType for Away {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        client_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        println!("Ejecutando AWAY");
        let mut clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

        let mut results = vec![];
        let client = clients.get_client_mut_by_id(client_id)?;
        if client.get_away_msg().is_some() {
            client.set_away_msg(None);
            results.push(cr::rpl_unaway());
        }else{
            client.set_away_msg(Some(self.message.clone()));
            results.push(cr::rpl_nowaway());
        }

        Ok(results)

    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
