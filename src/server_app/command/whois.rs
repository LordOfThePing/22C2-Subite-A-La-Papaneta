
use std::{sync::{Mutex, Arc}, any::Any};
use crate::{server_app::server_lib::{SharedChannelRepo, SharedClientRepo, Server}};
use crate::command_result::{self as cr, CommandResult};
use super::CommandType;

#[derive(Debug, PartialEq, Eq)]
pub struct WhoIs {
    pub nickmask: Vec<String>,
    pub server: Option<String>,
}


impl CommandType for WhoIs {
    fn execute(&self, _server: Arc<Mutex<Server>>, client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo, client_id: usize) -> Vec<CommandResult> {
        let client_repository = client_repository.read().unwrap();
        let mut userinfo: Vec<String> = Vec::new();
        
        for matchname in &self.nickmask {
            let sender_nick = client_repository.get_client_by_id(client_id).unwrap()
                .get_nickname()
                .unwrap();

            for client in client_repository.as_iter() {
                let cur_nickname = client.get_nickname().unwrap();
                if !client.is_valid() || sender_nick == cur_nickname || !client.has_info() {
                    continue;
                }
                let uinfo = client.get_username_info().clone();
                if cur_nickname.contains(matchname) && !userinfo.contains(&uinfo){
                    userinfo.push(uinfo);
                }
            }
        }

        let mut vec = vec![];
        if userinfo.is_empty(){
            vec.push(cr::rpl_whoisreply("No matches found".to_string()));
        }
        for uinfo in userinfo {
            vec.push(cr::rpl_whoisreply(uinfo))
        }
        vec.push(cr::rpl_endofwhois());
        vec
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
