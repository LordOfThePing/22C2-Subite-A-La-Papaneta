use gtk::glib;
use crate::client_app::events::Event;
use super::observer::Observer;

pub struct CtcpViewController {
    pipe: glib::Sender<Event>,
}

impl CtcpViewController{
    pub fn new(pipe: glib::Sender<Event>) -> CtcpViewController{
        CtcpViewController{pipe}
    }
}

impl Observer for CtcpViewController {
    fn on_notify(&mut self, event: String, sender:String) {

        match self.pipe.send(Event::MessageFromCTCP(event, sender)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }

}
