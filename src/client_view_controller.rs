use gtk::glib;
use crate::observer::Observer;

pub enum Message {
    UpdateLabel(String),
}


pub struct ClientViewController{
    pipe: glib::Sender<Message>
}
impl ClientViewController{
    pub fn new(pipe: glib::Sender<Message>) -> ClientViewController {
        ClientViewController{
            pipe
        }
    }
}
impl Observer for ClientViewController {
    fn on_notify(&mut self, event: String) {
        self.pipe.send(Message::UpdateLabel(event));
    }
}