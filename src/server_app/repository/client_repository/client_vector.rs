use crate::server_app::client_info::ClientInfo;

use super::ClientRepository;

pub struct ClientVector {
    clients: Vec<ClientInfo>,
}

pub fn new() -> ClientVector {
    ClientVector { clients: vec![] }
}

impl ClientRepository for ClientVector {
    fn add_client(&mut self, new_client: ClientInfo) -> usize {
        self.clients.push(new_client);
        self.clients.len()
    }

    fn set_password(&mut self, id: usize, password: String) -> bool {
        let client = self.get_client_mut_by_id(id);
        match client {
            Some(c) => {
                c.set_password(Some(password));
                true
            }
            None => false,
        }
    }

    fn set_nickname(&mut self, id: usize, nickname: String) -> bool {
        let client_option = self.get_client_mut_by_id(id);
        if client_option.is_none() {
            return false;
        }
        let client = client_option.unwrap();
        match client.get_password() {
            Some(_) => {
                client.set_nickname(Some(nickname));
                true
            }
            None => false,
        }
    }

    fn set_username(&mut self, _id: usize, _username: String) -> bool {
        true
    }
    fn set_real_name(&mut self, _id: usize, _real_name: String) -> bool {
        true
    }
    fn get_client_mut_by_id(&mut self, id: usize) -> Option<&mut ClientInfo> {
        self.clients.get_mut(id - 1 )
    }

    fn get_client_by_id(&self, id: usize) -> Option<&ClientInfo> {
        self.clients.get(id - 1)
    }

    fn get_client_by_nickname(&self, nickname: String) -> Option<&ClientInfo> {
        self.clients
            .iter()
            .find(|&client| client.get_nickname() == Some(nickname.clone()))
    }

    fn get_client_mut_by_nickname(&mut self, nickname: String) -> Option<&mut ClientInfo> {
        self.clients
            .iter_mut()
            .find(|client| client.get_nickname() == Some(nickname.clone()))
    }

    fn as_iter_mut(&mut self) -> Box<dyn Iterator<Item = ClientInfo>> {
        Box::new(self.clients.clone().into_iter())
    }

    fn remove_by_id(&mut self, id: usize, reason: String) -> Result<(), ()> {
        match self.get_client_mut_by_id(id) {
            Some(c) => {
                c.set_quit_msg(reason);
                c.soft_delete();
                Ok(())
            }
            _ => Err(()),
        }
    }
    fn as_iter(&self) -> Box<dyn Iterator<Item = ClientInfo>> {
        Box::new(self.clients.clone().into_iter())
    }
}


/*
#[test]
pub fn add_client_works() {
    let mut c = ClientInfo::new();
    c.set_nickname(Some("Juan".to_string()));
    let mut cv = new();
    assert!(cv.clients.len() == 0);
    let _id = cv.add_client(c);
    assert!(cv.clients.len() == 1);
}
#[test]
pub fn get_client_by_id_works() {
    let mut c = ClientInfo::new();
    c.set_nickname(Some("Juan".to_string()));
    let mut cv = new();
    let id = cv.add_client(c);
    assert!(cv.get_client_by_id(id).is_some())
}
*/
