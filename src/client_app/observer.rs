//! Implementation of the Observer design pattern
pub trait Observer {
    fn on_notify(&mut self, event: String, sender: String);
}
