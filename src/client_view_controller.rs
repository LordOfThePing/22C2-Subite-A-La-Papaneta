use crate::observer::Observer;

use crate::events::Event;
use crate::utils::tokenizer;
use gtk::glib;

pub struct ClientViewController {
    pipe: glib::Sender<Event>,
}
impl ClientViewController {
    pub fn new(pipe: glib::Sender<Event>) -> ClientViewController {
        ClientViewController { pipe }
    }
    fn parse(&self, event: String) -> Vec<String> {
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
        match event_parsed[0].as_str() {
            "321" => match self.pipe.send(Event::ListStartMessage) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            "322" => {
                match self
                    .pipe
                    .send(Event::ListItemMessage(event_parsed[1].clone()))
                {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "323" => match self.pipe.send(Event::ListEndMessage) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            _ => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
        }
    }
}
