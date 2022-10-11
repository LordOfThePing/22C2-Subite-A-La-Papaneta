use crate::server_lib::Server;

pub trait ServerFactory {
    fn create_server(&self, filepath: String) -> Server;
}
