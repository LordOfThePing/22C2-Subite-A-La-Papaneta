use super::CommandType;

use crate::command_result::{self as cr, CommandResult};
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;
use crate::server_app::server_lib::{
    Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
};
use crate::server_app::utils::bnfgenerator;
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Kick {
    pub prefix: Option<String>,
    pub channel_names: Vec<String>,
    pub nicknames: Vec<String>,
    pub comment: Option<String>,
}

impl CommandType for Kick {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut connections = connection_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_mut_by_id(connection_id)?;
        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado y me llega un mensaje user lo logeo y agrego a client info.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                //Si me lo manda un server hago el kick command normal
                (
                    self.execute_kick(client_repository, channel_repository, self.prefix.clone()),
                    bnfgenerator::kick_msg(
                        self.prefix.clone(),
                        self.channel_names.clone(),
                        self.nicknames.clone(),
                        self.comment.clone(),
                    ),
                )
            }
            ConnectionType::User => {
                //Si un user ya logeado me manda un kick, pregunto si es oper primero.

                (
                    self.execute_kick(
                        client_repository.clone(),
                        channel_repository.clone(),
                        connection.con_name.clone(),
                    ),
                    bnfgenerator::kick_msg(
                        connection.con_name.clone(),
                        self.channel_names.clone(),
                        self.nicknames.clone(),
                        self.comment.clone(),
                    ),
                )
            }
        };

        //Broadcast to other servers
        let server_r_lock = server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap() {
                continue;
            }
            let sender = server
                .sender_client
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;

            sender
                .send(ServerResponse::Message(broadcast_msg.clone()))
                .map_err(|err| -> BE { BE::new(err, "Couldn't send to server via channel") })?;
        }
        result
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn server_expects_response(&self) -> bool {
        false
    }
}

impl Kick {
    pub fn execute_kick(
        &self,
        client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        requestor_name: Option<String>,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let mut results = vec![];
        let mut channels = channel_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
        let clients = client_repository
            .write()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
        if self.channel_names.len() != self.nicknames.len() {
            results.push(cr::err_badchanmask());
        } else if let Some(name) = requestor_name {
            for (ch, ni) in self.channel_names.iter().zip(self.nicknames.iter()) {
                match channels.get_channel_mut_by_name((*ch).clone()) {
                    Ok(chan) => {
                        let client = clients.get_client_by_nickname((*ni).clone())?;
                        let cr = chan.kick_user(client, name.clone(), self.comment.clone());
                        results.push(cr);

                        if client.sender_client.is_some()
                            && chan.is_oper(name.clone())
                            && !chan.is_oper(client.get_nickname().unwrap())
                        {
                            let com = match self.comment.clone() {
                                Some(c) => cr::rpl_youwerekicked(chan.name.clone(), c),
                                None => cr::rpl_youwerekicked(chan.name.clone(), String::from("")),
                            };
                            client
                                .sender_client
                                .clone()
                                .unwrap()
                                .lock()
                                .map_err(|err| -> BE { BE::new(err, "Poisoned Sender Client") })?
                                .send(ServerResponse::Message(com.to_string()))
                                .map_err(|err| -> BE { BE::new(err, "") })?;
                        }
                    }
                    Err(_) => {
                        results.push(cr::err_nosuchchannel((*ch).clone()));
                    }
                }
            }
        } else {
            results.push(cr::err_nonickname());
        }

        Ok(results)
    }
}

#[cfg(test)]
mod test {
    use crate::server_app::{
        channel::Channel, client_handler::ServerResponse, test_utils::*, utils::bnfparser,
    };

    #[test]
    fn kick_works_when_sent_by_oper() {
        let (
            server_b,
            _mock_sv_a,
            _mock_sv_c,
            mock_c2,
            mock_c6,
            client_r,
            channel_r,
            server_r,
            conn_r,
        ) = init2();

        let mut new_channel = Channel::new("#chan".to_string(), &mock_c2.client_info, None);
        new_channel.add_client(&mock_c6.client_info);

        channel_r.write().unwrap().add_channel(new_channel);

        assert!(channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#chan".to_string())
            .unwrap()
            .user_in_channel("user6".to_string()));

        let mut kick_cmd = bnfparser::parse("KICK #chan user6".to_string()).unwrap();
        kick_cmd
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r, channel_r.clone(), server_r)
            .unwrap();

        assert!(!channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#chan".to_string())
            .unwrap()
            .user_in_channel("user6".to_string()));
    }

    #[test]
    fn kick_works_when_sent_by_sv() {
        let (
            server_b,
            _mock_sv_a,
            mock_sv_c,
            mock_c2,
            mock_c6,
            client_r,
            channel_r,
            server_r,
            conn_r,
        ) = init2();

        let mut new_channel = Channel::new("#chan".to_string(), &mock_c2.client_info, None);
        new_channel.add_client(&mock_c6.client_info);

        channel_r.write().unwrap().add_channel(new_channel);

        assert!(channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#chan".to_string())
            .unwrap()
            .user_in_channel("user6".to_string()));

        let mut kick_cmd = bnfparser::parse(":user2 KICK #chan user6".to_string()).unwrap();
        kick_cmd
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r, client_r, channel_r.clone(), server_r)
            .unwrap();

        assert!(!channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#chan".to_string())
            .unwrap()
            .user_in_channel("user6".to_string()));
    }

    #[test]
    fn kick_broadcasts_to_adj_servers() {
        let (
            server_b,
            mock_sv_a,
            mock_sv_c,
            mock_c2,
            mock_c6,
            client_r,
            channel_r,
            server_r,
            conn_r,
        ) = init2();

        let mut new_channel = Channel::new("#chan".to_string(), &mock_c2.client_info, None);
        new_channel.add_client(&mock_c6.client_info);

        channel_r.write().unwrap().add_channel(new_channel);

        let mut kick_cmd = bnfparser::parse("KICK #chan user6".to_string()).unwrap();
        kick_cmd
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r, channel_r.clone(), server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            ServerResponse::Message(":user2 KICK #chan user6\n".to_string()),
            recv_by_a
        );

        let recv_by_c = mock_sv_c.receiver.recv().unwrap();
        assert_eq!(
            ServerResponse::Message(":user2 KICK #chan user6\n".to_string()),
            recv_by_c
        );

        assert!(!channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#chan".to_string())
            .unwrap()
            .user_in_channel("user6".to_string()));
    }
}
