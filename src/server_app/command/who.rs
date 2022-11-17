
use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct Who {
    pub query: Option<String>,
    pub oper: bool,
}

impl CommandType for Who {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        let mut nicknames: Vec<String> = vec![];
        let client_repository = client_repository.read().unwrap();
        let sender_nick = client_repository.get_client_by_id(client_id)
            .unwrap()
            .get_nickname()
            .unwrap();
        
        match &self.query{
            Some(query) => {
                let filter = !(query == "*" || query == "0");
                for mut client in client_repository.as_iter() {
                    let cur_nickname = client.get_nickname().unwrap();
                    if !client.is_valid() || sender_nick == cur_nickname {
                        continue;
                    }
        
                    let oper_filter = client.is_operator() || !self.oper;
                    if (cur_nickname.contains(query) || !filter) && oper_filter {
                        nicknames.push(cur_nickname);
                    }
                }
            }
            None => {
                for client in client_repository.as_iter(){
                    let cur_nickname = client.get_nickname().unwrap();
                    if !client.is_valid() || sender_nick == cur_nickname {
                        continue;
                    }
                    nicknames.push(cur_nickname);
                }
            },
        }

        let mut vec = vec![];
        for nickname in nicknames {
            vec.push(cr::rpl_whoreply(nickname))
        }
        vec.push(cr::rpl_endofwho());
        vec
      
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
