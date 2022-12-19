use super::CommandType;
use crate::server_app::biblical_error::{BiblicalError as BE, BiblicalError};
use crate::server_app::client_handler::ServerResponse;
use crate::server_app::connection_info::ConnectionType;

use crate::server_app::server_lib::{SharedChannelRepo, SharedConnectionRepo, SharedServerRepo};
use crate::server_app::utils::bnfgenerator;
use crate::{
    command_result::{self as cr, CommandResult},
    server_app::server_lib::{Server, SharedClientRepo},
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    pub prefix: Option<String>,
    pub quit_message: Option<String>,
}

impl CommandType for Quit {
    fn execute(
        &self,
        server: Arc<Mutex<Server>>,
        connection_repository: SharedConnectionRepo,
        client_repository: SharedClientRepo,
        _channel_repository: SharedChannelRepo,
        server_repository: SharedServerRepo,
        connection_id: usize,
    ) -> Result<Vec<CommandResult>, BiblicalError> {
        let connections = connection_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;

        let connection = connections.get_connection_by_id(connection_id)?.clone();
        drop(connections);

        let (result, broadcast_msgs) = match connection.con_type {
            ConnectionType::NotLogged => {
                //Si no esta logeado que no pueda mandar un away.
                return Ok(vec![cr::err_notlogged()]);
            }
            ConnectionType::Server => {
                match (self.prefix.clone(), self.quit_message.clone()) {
                    //If server is telling us to QUIT user (prefix)
                    (Some(nickname), Some(quit_message)) => {
                        let mut sv = server
                            .lock()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;
                        let result = sv.quit_user(nickname, quit_message.clone())?;
                        let broadcast_msgs = vec![bnfgenerator::quit_msg(
                            &self.prefix.clone().unwrap(),
                            &quit_message,
                        )];

                        (Ok(vec![result]), broadcast_msgs)
                    }
                    //If message comes from server who failed (Client Handler sends QUIT :Connection Failed) on failure
                    //In this case there would be no prefix and we can assume the server has disconnected
                    (None, _) => {
                        let quitting_server = connection.con_name.clone().unwrap();
                        let mut conn_r_lock =
                            connection_repository.write().map_err(|err| -> BE {
                                BE::new(err, "Poisoned Connectoin Repository")
                            })?;

                        conn_r_lock.remove_by_id(connection_id)?;
                        drop(conn_r_lock);

                        let client_r_lock = client_repository
                            .read()
                            .map_err(|err| -> BE { BE::new(err, "Poisoned Client Repository") })?;
                        //All clients accessed via quitting server
                        let quitting_nicknames = client_r_lock
                            .as_iter()
                            .filter(|client| {
                                client.adyacent_servername == Some(quitting_server.clone())
                            })
                            .map(|client| client.get_nickname().unwrap());

                        let broadcast_msgs: Vec<String> = quitting_nicknames
                            .map(|nick| bnfgenerator::quit_msg(&nick, "Server Quitted"))
                            .collect();

                        (Ok(vec![]), broadcast_msgs)
                    }
                    _ => return Ok(vec![cr::err_needmoreparams("QUIT".to_string())]),
                }
            }
            ConnectionType::User => {
                let nickname = connection.con_name.clone().unwrap();
                let msg = match &self.quit_message {
                    Some(m) => m.clone(),
                    None => nickname.clone(),
                };

                let mut sv = server
                    .lock()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Server") })?;

                let result = sv.quit_user(nickname.clone(), msg)?;
                let quit_message = match &self.quit_message {
                    Some(msg) => msg.clone(),
                    None => "".to_string(),
                };

                let mut connection_r_lock = connection_repository
                    .write()
                    .map_err(|err| -> BE { BE::new(err, "Poisoned Connection Repository") })?;

                connection_r_lock.remove_by_name(nickname)?;
                drop(connection_r_lock);

                let broadcast_msgs = vec![bnfgenerator::quit_msg(
                    &connection.con_name.clone().unwrap(),
                    &quit_message,
                )];
                (Ok(vec![result]), broadcast_msgs)
            }
        };

        //Broadcast to other servers
        let server_r_lock = server_repository
            .read()
            .map_err(|err| -> BE { BE::new(err, "Poisoned Server Repository") })?;

        for server in server_r_lock.as_iter() {
            //Dont send it back to the same server
            if server.server_name == connection.con_name.clone().unwrap()
                && matches!(connection.con_type, ConnectionType::Server)
            {
                continue;
            }
            let sender = server
                .sender_client
                .lock()
                .map_err(|err| -> BE { BE::new(err, "Poisoned Server Sender") })?;
            for broadcast_msg in &broadcast_msgs {
                sender
                    .send(ServerResponse::Message(broadcast_msg.clone()))
                    .map_err(|err| -> BE { BE::new(err, "Couldn't send to server via channel") })?;
            }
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
    use crate::server_app::{client_handler::ServerResponse, test_utils::*, utils::bnfparser};
    #[test]
    fn quit_works_if_sent_by_user() {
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

        let mut quit_msg = bnfparser::parse("QUIT :playing badmington".to_string()).unwrap();
        quit_msg
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        assert!(
            !client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );
    }

    #[test]
    fn quit_works_if_sent_by_sv() {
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

        let mut quit_msg = bnfparser::parse(":user2 QUIT :playing badmington".to_string()).unwrap();
        quit_msg
            .set_connection(mock_sv_c.con_id)
            .execute(
                server_b,
                conn_r.clone(),
                client_r.clone(),
                channel_r,
                server_r,
            )
            .unwrap();

        assert!(
            !client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );
    }

    #[test]
    fn quit_works_if_sent_by_failing_sv() {
        let (server_b, _mock_sv_a, mock_sv_c, _mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        assert!(&conn_r
            .read()
            .unwrap()
            .get_connection_by_id(mock_sv_c.con_id)
            .is_ok());

        let mut quit_msg = bnfparser::parse("QUIT :Connection Error".to_string()).unwrap();
        quit_msg
            .set_connection(mock_sv_c.con_id)
            .execute(server_b, conn_r.clone(), client_r, channel_r, server_r)
            .unwrap();

        assert!(conn_r
            .read()
            .unwrap()
            .get_connection_by_id(mock_sv_c.con_id)
            .is_err());
    }

    #[test]
    fn quit_broadcasts_message() {
        let (server_b, mock_sv_a, mock_sv_c, mock_c2, client_r, channel_r, server_r, conn_r) =
            init();

        assert!(
            &client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );

        let mut quit_msg = bnfparser::parse("QUIT :playing badmington".to_string()).unwrap();
        quit_msg
            .set_connection(mock_c2.con_id)
            .execute(server_b, conn_r, client_r.clone(), channel_r, server_r)
            .unwrap();

        let recv_by_a = mock_sv_a.receiver.recv().unwrap();
        assert_eq!(
            recv_by_a,
            ServerResponse::Message(":user2 QUIT :playing badmington\n".to_string())
        );
        let recv_by_c = mock_sv_c.receiver.recv().unwrap();
        assert_eq!(
            recv_by_c,
            ServerResponse::Message(":user2 QUIT :playing badmington\n".to_string())
        );

        assert!(
            !client_r
                .read()
                .unwrap()
                .get_client_by_nickname("user2".to_string())
                .unwrap()
                .active
        );
    }
}
