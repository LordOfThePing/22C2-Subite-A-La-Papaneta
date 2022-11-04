use crate::observer::Observer;

use crate::events::Event;
use gtk::glib;
use crate::utils::tokenizer;

pub struct ClientViewController {
    pipe: glib::Sender<Event>,
}
impl ClientViewController {
    pub fn new(pipe: glib::Sender<Event>) -> ClientViewController {
        ClientViewController { pipe }
    }
}
impl Observer for ClientViewController {
    fn on_notify(&mut self, event: String) {
        //Parsear el STRING
        match self.pipe.send(Event::MessageFromServer(event)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}
