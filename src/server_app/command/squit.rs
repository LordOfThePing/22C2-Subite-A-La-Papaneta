use super::CommandType;
use crate::command_result::{self as cr};
use crate::server_app::{
    biblical_error::BiblicalError as BE, client_handler::ServerResponse,
    connection_info::ConnectionType, utils::bnfgenerator,
};
#[derive(Debug, PartialEq, Eq)]

pub struct SQuit {
    pub prefix: Option<String>,
    pub quitting_server: String,
    pub comment: Option<String>,
}

impl CommandType for SQuit {
    fn execute(
        &self,
        server: std::sync::Arc<std::sync::Mutex<crate::server_app::server_lib::Server>>,
        connection_repository: crate::server_app::server_lib::SharedConnectionRepo,
        client_repository: crate::server_app::server_lib::SharedClientRepo,
        _channel_repository: crate::server_app::server_lib::SharedChannelRepo,
        server_repository: crate::server_app::server_lib::SharedServerRepo,
        connection_id: usize,
    ) -> Result<
        Vec<crate::command_result::CommandResult>,
        crate::server_app::biblical_error::BiblicalError,
    > {
        let connection_r_lock = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
        let connection = connection_r_lock
            .get_connection_by_id(connection_id)?
            .clone();
        drop(connection_r_lock);

        let server_lock = server
            .lock()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Mutex") })?;
        let servername = server_lock.servername.clone();
        drop(server_lock);

        match connection.con_type {
            ConnectionType::NotLogged => Ok(vec![cr::err_noprivileges()]),
            ConnectionType::Server => {
                //If the message was received by quitting server,
                if connection.con_name.clone().unwrap() == self.quitting_server.clone() {
                    //Remove it from connections
                    let mut connection_r_lock = connection_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;
                    if connection_r_lock.remove_by_id(connection_id).is_err() {};
                    drop(connection_r_lock);

                    //All clients accesed via Quitting Server should also Quit
                    let mut client_r_lock = client_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                    let quitting_clients_nicknames: Vec<String> = client_r_lock
                        .as_iter()
                        .clone()
                        .filter(|client| {
                            client.adyacent_servername.clone() == Some(self.quitting_server.clone())
                        })
                        .map(|client| client.get_nickname().unwrap())
                        .collect();

                    for nick in quitting_clients_nicknames.clone() {
                        if client_r_lock
                            .remove_by_nickname(nick, "Server Quitted".to_string())
                            .is_err()
                        {};
                    }

                    drop(client_r_lock);

                    //Tell other servers to also do so
                    let server_r_lock = server_repository
                        .read()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

                    for server in server_r_lock
                        .as_iter()
                        .filter(|sv| sv.server_name != connection.con_name.clone().unwrap())
                    {
                        let sender_lock = server
                            .sender_client
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;

                        for nick in quitting_clients_nicknames.clone() {
                            let quit_msg = bnfgenerator::quit_msg(&nick, "Server Quitted");
                            sender_lock
                                .send(ServerResponse::Message(quit_msg))
                                .map_err(|err| -> BE {
                                    BE::new(err, "Couldn't send to server via Channel")
                                })?;
                        }
                    }
                    drop(server_r_lock);
                    //Remove from server repository
                    let mut server_r_lock = server_repository
                        .write()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

                    if server_r_lock
                        .remove_by_name(self.quitting_server.clone())
                        .is_err()
                    {};
                    return Ok(vec![]);
                }

                //If this is the server that has to quit
                if servername == self.quitting_server.clone() {
                    let squit_msg = bnfgenerator::squit_msg(
                        self.prefix.clone(),
                        &servername,
                        self.comment.clone(),
                    );

                    //Broadcast SQUIT to all adyacent servers
                    let server_r_lock = server_repository
                        .read()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;
                    for server in server_r_lock.as_iter() {
                        let sender_lock = server
                            .sender_client
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;

                        sender_lock
                            .send(ServerResponse::Message(squit_msg.clone()))
                            .map_err(|err| -> BE {
                                BE::new(err, "Couldn't send to server via Channel")
                            })?;
                    }
                }
                //Othewise, pass the message on
                else {
                    let squit_msg = bnfgenerator::squit_msg(
                        self.prefix.clone(),
                        &self.quitting_server,
                        self.comment.clone(),
                    );
                    let server_r_lock = server_repository
                        .read()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;
                    for server in server_r_lock.as_iter() {
                        let sender_lock = server
                            .sender_client
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
                        sender_lock
                            .send(ServerResponse::Message(squit_msg.clone()))
                            .map_err(|err| -> BE {
                                BE::new(err, "Couldn't send response via channel")
                            })?;
                    }
                }
                Ok(vec![])
            }
            ConnectionType::User => {
                let result = vec![];
                let client_r_lock = client_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;

                //User must be oper to quit a server
                match client_r_lock.get_client_by_nickname(connection.con_name.unwrap()) {
                    Ok(client) => {
                        if !client.is_operator() {
                            return Ok(vec![cr::err_noprivileges()]);
                        }
                    }
                    Err(_) => return Ok(vec![cr::err_noclient()]),
                }

                //Broadcast to all adyacent servers
                let broadcast_msg = bnfgenerator::squit_msg(
                    self.prefix.clone(),
                    &self.quitting_server,
                    self.comment.clone(),
                );
                let server_r_lock = server_repository
                    .read()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;
                for server in server_r_lock.as_iter() {
                    let sender_lock = server
                        .sender_client
                        .lock()
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
                    sender_lock
                        .send(ServerResponse::Message(broadcast_msg.clone()))
                        .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
                }

                Ok(result)
            }
        }
    }

    fn server_expects_response(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use crate::server_app::{client_handler::ServerResponse, utils::bnfparser};

    #[test]
    fn server_b_tells_server_a_to_quit_all_clients_from_cde_when_server_c_quits_by_error() {
        /*
                                        serverD
                                        /
        serverA --- serverB --- serverC             QUIT :connecton failed
                                        \
                                        serverE
        */

        let (server_b, mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut quit_command_from_c =
            bnfparser::parse("QUIT :Connection Failed".to_string()).unwrap();
        quit_command_from_c
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r, client_r, channel_r, server_r)
            .unwrap();

        let mut received_from_b = vec![];
        for _ in 0..3 {
            received_from_b.push(mock_sv_a.receiver.recv().unwrap());
        }

        for recv in &received_from_b {
            println!("{:?}", recv);
        }
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user3 QUIT :Server Quitted\n".to_string()
        )));
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user4 QUIT :Server Quitted\n".to_string()
        )));
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user5 QUIT :Server Quitted\n".to_string()
        )));
    }

    #[test]
    fn server_b_tells_server_a_to_quit_all_clients_from_cde_when_server_c_quits() {
        let (server_b, mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut squit_command_from_c =
            bnfparser::parse("SQUIT serverC :Maintainance".to_string()).unwrap();
        squit_command_from_c
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r, client_r, channel_r, server_r)
            .unwrap();

        let mut received_from_b = vec![];
        for _ in 0..3 {
            let received = mock_sv_a.receiver.recv().unwrap();
            println!("{:?}", received);
            received_from_b.push(received);
        }

        for recv in &received_from_b {
            println!("{:?}", recv);
        }
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user3 QUIT :Server Quitted\n".to_string()
        )));
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user4 QUIT :Server Quitted\n".to_string()
        )));
        assert!(received_from_b.contains(&ServerResponse::Message(
            ":user5 QUIT :Server Quitted\n".to_string()
        )));
    }

    #[test]
    fn server_b_tells_server_a_and_server_c_he_quits_when_told_by_oper() {
        let (server_b, mock_sv_a, mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut quit_command_from_client =
            bnfparser::parse(":user2 SQUIT serverB :Mantainance".to_string()).unwrap();

        //Set user2 as Oper
        client_r
            .write()
            .unwrap()
            .get_client_mut_by_nickname("user2".to_string())
            .unwrap()
            .oper = true;

        quit_command_from_client
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r, channel_r, server_r)
            .unwrap();

        let a_received_from_b = mock_sv_a.receiver.recv().unwrap();
        let c_received_from_b = mock_sv_c.receiver.recv().unwrap();

        println!("{:?}", a_received_from_b);
        println!("{:?}", c_received_from_b);

        assert_eq!(
            a_received_from_b,
            ServerResponse::Message(":user2 SQUIT serverB :Mantainance\n".to_string())
        );
        assert_eq!(
            c_received_from_b,
            ServerResponse::Message(":user2 SQUIT serverB :Mantainance\n".to_string())
        );
    }

    #[test]
    fn if_quitting_server_not_this_and_not_sender_then_broadcast_oper() {
        let (server_b, mock_sv_a, _mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut quit_msg = bnfparser::parse("SQUIT serverH :Mantainance".to_string()).unwrap();
        quit_msg
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message("SQUIT serverH :Mantainance\n".to_string())
        );
    }

    #[test]
    fn if_quitting_server_not_this_and_not_sender_then_broadcast() {
        let (server_b, mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut quit_msg = bnfparser::parse("SQUIT serverH :Mantainance".to_string()).unwrap();
        quit_msg
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message("SQUIT serverH :Mantainance\n".to_string())
        );
    }

    #[test]
    fn if_this_is_quitting_server_then_broadcast() {
        let (server_b, mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            crate::server_app::test_utils::init();

        let mut quit_msg = bnfparser::parse("SQUIT serverB :Restart".to_string()).unwrap();
        quit_msg
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message("SQUIT serverB :Restart\n".to_string())
        );

        let recv_by_c = mock_sv_c.receiver.recv().unwrap();
        assert_eq!(
            recv_by_c,
            ServerResponse::Message("SQUIT serverB :Restart\n".to_string())
        );
    }
}
