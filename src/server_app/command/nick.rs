use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Nick {
    pub prefix: Option<String>,
    pub nickname: String,
    pub hopcount: Option<u8>,
}

impl CommandType for Nick {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Result<Vec<CommandResult>, BiblicalError> {

        let mut clients = client_repository.write().map_err(|err|
            -> BE {BE::new(err, "Poisoned Client Repository")})?;

        let mut result = vec![];
        let client = clients.get_client_mut_by_id(client_id)?;
            match client.get_password(){
                None => {
                    result.push(cr::err_nopassword());
                },
                Some(_) => {
                    client.set_nickname(Some(self.nickname.clone()));
                    result.push(cr::ok());
                }
            }
        Ok(result)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}