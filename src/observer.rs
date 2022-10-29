pub trait Observer {
    fn on_notify(&mut self, event: String);
}
