use std::{
    any::Any,
    sync::{Arc, Mutex},
};

use super::CommandType;
use crate::command_result as cr;
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::utils::bnfgenerator;
use crate::{
    command_result::CommandResult,
    server_app::{
        biblical_error::{BiblicalError, BiblicalError as BE},
        connection_info::ConnectionType,
        server_lib::{
            Server, SharedChannelRepo, SharedClientRepo, SharedConnectionRepo, SharedServerRepo,
        },
    },
};

#[derive(Debug, PartialEq, Eq)]
pub struct ChannelMode {
    pub prefix: Option<String>,
    pub channel_name: String,
    pub operation: char,
    pub flags: String,
    pub arg: Option<String>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct UserMode {
    pub prefix: Option<String>,
    pub nickname: String,
    pub operation: char,
    pub flags: String,
}

impl CommandType for ChannelMode {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        _client_repository: SharedClientRepo,
        channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;

        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar oper.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                let mut results = vec![];
                //let requester_nick = self.prefix.unwrap();
                let mut channel_repository = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                let channel = channel_repository
                    .get_channel_mut_by_name(self.channel_name.clone())
                    .unwrap();
                //Try to execute flags that dont require arguments
                let argless_flags: Vec<char> = self
                    .flags
                    .chars()
                    .filter(|c| "pistnmb".contains(*c))
                    .collect();
                println!("flags: {:?}", self.flags);
                println!("arg-less flags: {:?}", argless_flags);
                for flag in argless_flags {
                    results.extend(channel.update_mode(self.operation, flag, self.arg.clone()));
                }
                //If an argument was received, look for first flag that uses operator
                let first_not_argless_flag = self.flags.chars().find(|c| "olvk".contains(*c));
                if self.arg.is_some() {
                    if let Some(flag) = first_not_argless_flag {
                        results.extend(channel.update_mode(self.operation, flag, self.arg.clone()));
                    }
                }
                let flag_arg = format!("{}{}", self.operation, self.flags);
                let arg = match &self.arg {
                    Some(a) => a,
                    None => "",
                };
                let pref = match &self.prefix {
                    None => "".to_string(),
                    Some(p) => p.clone(),
                };
                (
                    Ok(results),
                    bnfgenerator::channel_mode_msg(pref, &self.channel_name, &flag_arg, arg),
                )
            }
            ConnectionType::User => {
                let mut channel_repository = channel_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Channel Repository") })?;
                match channel_repository.get_channel_mut_by_name(self.channel_name.clone()) {
                    Err(_) => return Ok(vec![cr::err_nosuchchannel(self.channel_name.clone())]),
                    Ok(channel) => {
                        let mut results = vec![];
                        let requester_nick = connection.con_name.clone().unwrap();
                        //If user is oper
                        if channel.is_oper(requester_nick.clone()) {
                            //Try to execute flags that dont require arguments
                            let argless_flags: Vec<char> = self
                                .flags
                                .chars()
                                .filter(|c| "pistnmb".contains(*c))
                                .collect();
                            println!("flags: {:?}", self.flags);
                            println!("arg-less flags: {:?}", argless_flags);
                            for flag in argless_flags {
                                results.extend(channel.update_mode(
                                    self.operation,
                                    flag,
                                    self.arg.clone(),
                                ));
                            }
                            //If an argument was received, look for first flag that uses operator
                            let first_not_argless_flag =
                                self.flags.chars().find(|c| "olvk".contains(*c));
                            if self.arg.is_some() {
                                match first_not_argless_flag {
                                    Some(flag) => {
                                        results.extend(channel.update_mode(
                                            self.operation,
                                            flag,
                                            self.arg.clone(),
                                        ));
                                    }
                                    //No real flag was sent by user
                                    None => return Ok(vec![cr::err_unknowncommand()]),
                                }
                            }
                            let flag_arg = format!("{}{}", self.operation, self.flags);
                            let arg = match &self.arg {
                                Some(a) => a,
                                None => "",
                            };
                            (
                                Ok(results),
                                bnfgenerator::channel_mode_msg(
                                    requester_nick,
                                    &self.channel_name,
                                    &flag_arg,
                                    arg,
                                ),
                            )
                        } else {
                            return Ok(vec![cr::err_chanoprivsneeded(channel.name.clone())]);
                        }
                    }
                }
            }
        };
        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && connection.con_type == ConnectionType::Server
            {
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

impl CommandType for UserMode {
    fn execute(
        &self,
        _server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        _server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connections.get_connection_by_id(connection_id)?;

        let (result, broadcast_msg) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar oper.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                let mut results = vec![];
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let client = client_repository
                    .get_client_mut_by_nickname(self.nickname.clone())
                    .unwrap();
                let flags: Vec<char> = self
                    .flags
                    .chars()
                    .into_iter()
                    .filter(|c| "iswo".to_string().contains(*c))
                    .collect();
                for flag in flags {
                    results.push(client.update_mode(self.operation, flag));
                }
                let flag_arg = format!("{}{}", self.operation, self.flags);
                (
                    Ok(results),
                    bnfgenerator::user_mode_msg(
                        self.prefix.as_ref().unwrap(),
                        &self.nickname,
                        &flag_arg,
                    ),
                )
            }
            ConnectionType::User => {
                let mut results = vec![];
                let mut client_repository = client_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                let flags: Vec<char> = self
                    .flags
                    .chars()
                    .into_iter()
                    .filter(|c| "iswo".to_string().contains(*c))
                    .collect();
                let sender = client_repository
                    .get_client_by_nickname(connection.con_name.clone().unwrap())?;
                if sender.is_operator() {
                    match client_repository.get_client_mut_by_nickname(self.nickname.clone()) {
                        Err(_) => return Ok(vec![cr::err_nosuchnick(self.nickname.clone())]),
                        Ok(client) => {
                            for flag in flags {
                                results.push(client.update_mode(self.operation, flag));
                            }

                            let flag_arg = format!("{}{}", self.operation, self.flags);
                            (
                                Ok(results),
                                bnfgenerator::user_mode_msg(
                                    connection.con_name.as_ref().unwrap(),
                                    &self.nickname,
                                    &flag_arg,
                                ),
                            )
                        }
                    }
                } else {
                    return Ok(vec![cr::err_noprivileges()]);
                }
            }
        };
        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && connection.con_type == ConnectionType::Server
            {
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
        //Broadcast to other servers
        let server_r_lock = _server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && connection.con_type == ConnectionType::Server
            {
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

#[cfg(test)]
mod test {
    use crate::command_result as cr;
    use crate::server_app::channel::Channel;
    use crate::server_app::{client_handler::ServerResponse, test_utils::*, utils::bnfparser};
    #[test]
    fn usermode_works_if_sent_by_user() {
        let (server_b, _mock_sv_a, _mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        assert!(
            &client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );

        let mut mode_msg = bnfparser::parse("MODE user2 +i".to_string()).unwrap();
        assert!(!client_r
            .read()
            .unwrap()
            .get_client_by_nickname("user2".to_string())
            .unwrap()
            .is_invisible());
        assert_eq!(
            mode_msg
                .set_connection(mock_c2.con_id)
                .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
                .unwrap(),
            vec![cr::ok()]
        );

        //assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().is_operator());
        assert!(client_r
            .read()
            .unwrap()
            .get_client_by_nickname("user2".to_string())
            .unwrap()
            .is_invisible());
    }

    #[test]
    fn usermode_works_if_sent_by_sv() {
        let (server_b, _mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        assert!(
            &client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );

        let mut mode_msg = bnfparser::parse(":user2 MODE user2 +i".to_string()).unwrap();
        assert_eq!(
            mode_msg
                .set_connection(mock_sv_c.con_id)
                .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
                .unwrap(),
            vec![cr::ok()]
        );
    }
    #[test]
    fn channelmode_works_if_sent_by_user() {
        let (server_b, _mock_sv_a, _mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            init();
        let binding = client_r.read().unwrap();
        let c = binding.get_client_by_nickname("user2".to_string()).unwrap();
        assert!(c.active);

        let channel1 = Channel::new("#channel1".to_string(), c, Some("testKey".to_string()));
        channel_r.write().unwrap().add_channel(channel1);
        let mut mode_msg = bnfparser::parse("MODE #channel1 +i".to_string()).unwrap();
        assert!(!client_r
            .read()
            .unwrap()
            .get_client_by_nickname("user2".to_string())
            .unwrap()
            .is_invisible());
        assert_eq!(
            mode_msg
                .set_connection(mock_c2.con_id)
                .execute(
                    server_b,
                    conn_r,
                    client_r.clone(),
                    channel_r.clone(),
                    server_r
                )
                .unwrap(),
            vec![cr::ok()]
        );

        //assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().is_operator());
        assert!(channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#channel1".to_string())
            .unwrap()
            .is_invite_only());
    }

    #[test]
    fn channelmode_works_if_sent_by_sv() {
        let (server_b, _mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        let binding = client_r.read().unwrap();
        let c = binding.get_client_by_nickname("user2".to_string()).unwrap();
        assert!(c.active);

        let channel1 = Channel::new("#channel1".to_string(), c, Some("testKey".to_string()));
        channel_r.write().unwrap().add_channel(channel1);
        let mut mode_msg = bnfparser::parse(":user2 MODE #channel1 +i".to_string()).unwrap();
        assert!(!client_r
            .read()
            .unwrap()
            .get_client_by_nickname("user2".to_string())
            .unwrap()
            .is_invisible());
        assert_eq!(
            mode_msg
                .set_connection(mock_sv_c.con_id)
                .execute(
                    server_b,
                    conn_r,
                    client_r.clone(),
                    channel_r.clone(),
                    server_r
                )
                .unwrap(),
            vec![cr::ok()]
        );

        //assert!(!client_r.read().unwrap().get_client_by_nickname("user2".to_string()).unwrap().is_operator());
        assert!(channel_r
            .read()
            .unwrap()
            .get_channel_by_name("#channel1".to_string())
            .unwrap()
            .is_invite_only());
    }

    #[test]
    fn usermode_broadcasts_message() {
        let (server_b, mock_sv_a, mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        let mut mode_msg = bnfparser::parse("MODE user2 +i".to_string()).unwrap();
        mode_msg
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message(":user2 MODE user2 +i\n".to_string())
        );
        let recv_by_c = mock_sv_c.receiver.recv().unwrap();
        assert_eq!(
            recv_by_c,
            ServerResponse::Message(":user2 MODE user2 +i\n".to_string())
        );
    }

    #[test]
    fn channelmode_broadcasts_message() {
        let (server_b, mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        let binding = client_r.read().unwrap();
        let c = binding.get_client_by_nickname("user2".to_string()).unwrap();

        let channel1 = Channel::new("#channel1".to_string(), c, Some("testKey".to_string()));
        channel_r.write().unwrap().add_channel(channel1);
        let mut mode_msg = bnfparser::parse(":user2 MODE #channel1 +i".to_string()).unwrap();
        mode_msg
            .set_connection(mock_sv_c.con_id)
            .execute(
                server_b,
                conn_r,
                client_r.clone(),
                channel_r.clone(),
                server_r,
            )
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message(":user2 MODE #channel1 +i\n".to_string())
        );
    }
}
