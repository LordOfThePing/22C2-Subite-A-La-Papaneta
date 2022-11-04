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
    fn parse(&self, event: String) -> Vec<String>{
        let indice_desc = event.find(':').unwrap();
        let desc = &event.as_str()[indice_desc..];
        let code = &event.as_str()[1..4];
        let mut respuesta = vec![code.to_string(), desc.to_string()];

        respuesta
    }
}
impl Observer for ClientViewController {
    fn on_notify(&mut self, event: String) {
        //Parsear el STRING
        let event_parsed = self.parse(event.clone());
        match event_parsed[0]{
            String::from("353") => {
            }
        }
        match self.pipe.send(Event::MessageFromServer(event)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}
