use super::observer::Observer;

use super::events::Event;
use gtk::glib;

pub struct ClientViewController {
    pipe: glib::Sender<Event>,
}
impl ClientViewController {
    pub fn new(pipe: glib::Sender<Event>) -> ClientViewController {
        ClientViewController { pipe }
    }
    fn parse(&self, event: String) -> Vec<String> {
        let indice_desc = event.find(':').unwrap_or(0);
        let desc = &event.as_str()[indice_desc + 1..];
        let code = &event.as_str()[1..4];
        let respuesta = vec![code.to_string(), desc.to_string()];

        respuesta
    }
    fn parse_privmsg(&self, event: String) -> Vec<String> {
        //Siempre va a tener x lo menos 1 ':'
        let indice_msg = event.find(':').unwrap();
        let mut vec: Vec<String> = vec![];

        if let Some(indice_parentesis) = event.find('(') {
            //Ya que el mensaje podria tener un parentesis, si el mensaje es de un canal
            //El indice del primer parentesis es menor al indice del msg
            if indice_parentesis == 0 {
                //Si el indice es 0 significa q se nos metio una respuesta.
                return vec![];
            }
            if indice_msg > indice_parentesis {
                //Ej: Pedro (via #canal3): Hola.
                let channel = &event.as_str()[indice_parentesis + 5..indice_msg - 1];
                let user = &event.as_str()[..indice_parentesis];
                vec.push(channel.to_string());
                vec.push(user.to_string());
            } else {
                //Sino es un mensaje de usuario
                let user = &event.as_str()[..indice_msg];
                vec.push(user.to_string());
            }
        } else {
            //Si no encontro significa q es un mensaje de un usuario
            let user = &event.as_str()[..indice_msg];
            vec.push(user.to_string())
        }
        let msg = &event.as_str()[indice_msg + 1..];
        vec.push(msg.to_string());
        vec
    }
}
impl Observer for ClientViewController {
    fn on_notify(&mut self, event: String) {
        //Parsear el STRING
        let event_parsed = self.parse(event.clone());
        //println!("SIU: {:?}", event_parsed);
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
            "331" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::NoTopicMessage(channel)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "332" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::NoTopicMessage(channel)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "353" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                let users = String::from(&event_parsed[1].clone().as_str()[indice_desc + 1..]);
                match self.pipe.send(Event::NamesMessage(channel, users)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "366" => {
                //Nada x ahora
            }
            "377" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            "315" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            "473" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::CoudlntJoinChannelMessage(channel, event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            },
            "471" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::CoudlntJoinChannelMessage(channel, event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            },
            "474" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::CoudlntJoinChannelMessage(channel, event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            },
            "475" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::CoudlntJoinChannelMessage(channel, event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            },
            "405" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::CoudlntJoinChannelMessage(channel, event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "100" => {}
            "930" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc]);
                println!("{:?}", channel);
                match self.pipe.send(Event::MessageFromServer(event)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
                match self.pipe.send(Event::KickMessageFromServer(channel)) {
                    Ok(()) => println!("Mensaje enviado al pipe"),
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "341" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            "929" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => println!("Mensaje enviado al pipe"),
                Err(_) => println!("Error al enviar al pipe"),
            },
            "100" => {},


            _ => {
                //Si estoy aca significa q llego un mensaje privado, puedo parsear de nuevo para ver de quien es.
                let privmsg_parse = self.parse_privmsg(event.clone());
                println!("PRIVMSG PARSE{:?}", privmsg_parse);
                match privmsg_parse.len() {
                    3 => {
                        match self.pipe.send(Event::MessageFromChannel(
                            privmsg_parse[1].clone(),
                            privmsg_parse[0].clone(),
                            privmsg_parse[2].clone(),
                        )) {
                            Ok(()) => println!("Mensaje enviado al pipe"),
                            Err(_) => println!("Error al enviar al pipe"),
                        }
                    }
                    2 => {
                        match self.pipe.send(Event::MessageFromUser(
                            privmsg_parse[0].clone(),
                            privmsg_parse[1].clone(),
                        )) {
                            Ok(()) => println!("Mensaje enviado al pipe"),
                            Err(_) => println!("Error al enviar al pipe"),
                        }
                    }
                    _ => match self.pipe.send(Event::MessageFromServer(event)) {
                        Ok(()) => println!("Mensaje enviado al pipe"),
                        Err(_) => println!("Error al enviar al pipe"),
                    },
                }
            }
        }
    }
}
