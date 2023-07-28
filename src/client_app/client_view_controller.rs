//! Middle man between the GUI and the client
use super::observer::Observer;

use super::events::Event;
use crate::server_app::utils;
use gtk::glib;

/// It receives messages from the client that it re-sent from the server. Then it parses them and sends
/// an event to the GUI to be handled.
pub struct ClientViewController {
    pipe: glib::Sender<Event>,
}
impl ClientViewController {
    pub fn new(pipe: glib::Sender<Event>) -> ClientViewController {
        ClientViewController { pipe }
    }
    fn parse(event: String) -> Vec<String> {
        let indice_desc = event.find(':').unwrap_or(0);
        let desc = &event.as_str()[indice_desc + 1..];
        let code = &event.as_str()[1..4];
        let respuesta = vec![code.to_string(), desc.to_string()];

        respuesta
    }
    fn parse_privmsg(event: String) -> Vec<String> {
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
    fn on_notify(&mut self, event: String, _sender: String) {
        //Parsear el STRING
        println!("{:?}", event);
        if event == *"ERROR EN LA CONEXION" {
            match self.pipe.send(Event::ConnectionError) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            }
        }
        let event_parsed = ClientViewController::parse(event.clone());
        match event_parsed[0].as_str() {
            "321" => match self.pipe.send(Event::ListStartMessage) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "322" => {
                match self
                    .pipe
                    .send(Event::ListItemMessage(event_parsed[1].clone()))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "323" => match self.pipe.send(Event::ListEndMessage) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "331" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::NoTopicMessage(channel)) {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "332" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self.pipe.send(Event::NoTopicMessage(channel)) {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "353" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                let users = String::from(&event_parsed[1].clone().as_str()[indice_desc + 1..]);
                match self.pipe.send(Event::NamesMessage(channel, users)) {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "366" => {
                //Nada x ahora
            }
            "377" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "315" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "473" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self
                    .pipe
                    .send(Event::CouldntJoinChannelMessage(channel, event))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "471" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self
                    .pipe
                    .send(Event::CouldntJoinChannelMessage(channel, event))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "474" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self
                    .pipe
                    .send(Event::CouldntJoinChannelMessage(channel, event))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "475" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self
                    .pipe
                    .send(Event::CouldntJoinChannelMessage(channel, event))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "405" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc - 1]);
                match self
                    .pipe
                    .send(Event::CouldntJoinChannelMessage(channel, event))
                {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "930" => {
                let indice_desc = event_parsed[1].clone().find(':').unwrap();
                let channel = String::from(&event_parsed[1].clone().as_str()[1..indice_desc]);
                println!("{:?}", channel);
                match self.pipe.send(Event::MessageFromServer(event)) {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
                match self.pipe.send(Event::KickMessageFromServer(channel)) {
                    Ok(()) => {
                        if false {
                            println!("Mensaje enviado al pipe")
                        }
                    }
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            "341" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "929" => match self.pipe.send(Event::MessageFromServer(event)) {
                Ok(()) => {
                    if false {
                        println!("Mensaje enviado al pipe")
                    }
                }
                Err(_) => println!("Error al enviar al pipe"),
            },
            "100" => {}

            _ => {
                //Si estoy aca significa q llego un mensaje privado, puedo parsear de nuevo para ver de quien es.
                let privmsg_parse = ClientViewController::parse_privmsg(event.clone());
                //Parsear y si es DCC CHAT
                match privmsg_parse.len() {
                    3 => {
                        //User + Msg + Channel
                        match self.pipe.send(Event::MessageFromChannel(
                            privmsg_parse[1].clone(),
                            privmsg_parse[0].clone(),
                            privmsg_parse[2].clone(),
                        )) {
                            Ok(()) => {
                                if false {
                                    println!("Mensaje enviado al pipe")
                                }
                            }
                            Err(_) => println!("Error al enviar al pipe"),
                        }
                    }
                    2 => {
                        //User + Msg
                        let l: u8 = 1;
                        let c = (l as char).to_string();
                        if privmsg_parse[1].starts_with(&(" ".to_owned() + &c))
                            && privmsg_parse[1].ends_with(&c)
                        {
                            // <user> :{}DCC CHAT chat ip port{}
                            let mut tkns = utils::tokenizer(privmsg_parse[1].clone(), ' ');
                            if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "DCC CHAT chat "))
                            {
                                tkns[4].pop();
                                match self.pipe.send(Event::MessageToStartDCCChat(
                                    privmsg_parse[0].clone(),
                                    tkns[3].clone(),
                                    tkns[4].clone(),
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "DCC SEND "))
                            {
                                match self.pipe.send(Event::MessageToStartDCCSend(
                                    privmsg_parse[0].clone(),
                                    tkns[2].clone(),
                                    tkns[3].clone(),
                                    tkns[4].clone(),
                                    tkns[5].clone(),
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "REJECT CTC CHAT"))
                            {
                                println!("CTC Rejected by Receiving party");
                                match self
                                    .pipe
                                    .send(Event::CTCConnectionRejected(privmsg_parse[0].clone()))
                                {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "ACCEPT CTC CHAT"))
                            {
                                println!("CTC Accepted by Receiving party");
                                match self
                                    .pipe
                                    .send(Event::CTCConnectionAccepted(privmsg_parse[0].clone()))
                                {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "ACCEPT DCC SEND"))
                            {
                                println!("DCC Send Accepted by Receiving party");
                                match self.pipe.send(Event::DCCSendConnectionAccepted(
                                    privmsg_parse[0].clone(),
                                    None,
                                    None,
                                    None,
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "REJECT DCC SEND"))
                            {
                                println!("DCC Send Rejected by Receiving party");
                                match self.pipe.send(Event::DCCSendConnectionRejected(
                                    privmsg_parse[0].clone(),
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "DCC RESUME"))
                            {
                                println!("DCC Resumed Requested by Receiving party");
                                tkns[4].pop();
                                let offset = tkns[4].parse::<usize>().unwrap();
                                match self.pipe.send(Event::DCCSendConnectionAccepted(
                                    privmsg_parse[0].clone(),
                                    Some(tkns[2].clone()),
                                    Some(tkns[3].clone()),
                                    Some(offset),
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else if privmsg_parse[1]
                                .starts_with(&(" ".to_owned() + &c + "DCC ACCEPT"))
                            {
                                println!("DCC Resume Confirmed by Sending party");
                                tkns[4].pop();
                                match self.pipe.send(Event::DCCResumeAccepted(
                                    privmsg_parse[0].clone(),
                                    tkns[2].clone(),
                                )) {
                                    Ok(()) => {
                                        if false {
                                            println!("Mensaje enviado al pipe")
                                        }
                                    }
                                    Err(_) => println!("Error al enviar al pipe"),
                                }
                            } else {
                                //a
                            }
                        } else {
                            match self.pipe.send(Event::MessageFromUser(
                                privmsg_parse[0].clone(),
                                privmsg_parse[1].clone(),
                            )) {
                                Ok(()) => {
                                    if false {
                                        println!("Mensaje enviado al pipe")
                                    }
                                }
                                Err(_) => println!("Error al enviar al pipe"),
                            }
                        }
                    }
                    _ => match self.pipe.send(Event::MessageFromServer(event)) {
                        Ok(()) => {
                            if false {
                                println!("Mensaje enviado al pipe")
                            }
                        }
                        Err(_) => println!("Error al enviar al pipe"),
                    },
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_result as cr;
    #[test]
    fn parsea_correctamente() {
        let command = cr::rpl_liststart();
        let parse = ClientViewController::parse(command.to_string());
        assert_eq!(parse[0], "321".to_string());
        assert_eq!(parse[1], format!(" {}\n", command.description));

        let command = cr::rpl_list(
            "Canal".to_string(),
            "Visible".to_string(),
            "No topic".to_string(),
        );
        let parse = ClientViewController::parse(command.to_string());
        assert_eq!(parse[0], "322".to_string());
        assert_eq!(parse[1], format!(" {}\n", command.description));

        let command = cr::rpl_listend();
        let parse = ClientViewController::parse(command.to_string());
        assert_eq!(parse[0], "323".to_string());
        assert_eq!(parse[1], format!(" {}\n", command.description));
    }

    #[test]
    fn parsea_privmsg_correctamente() {
        let message = "Pedro: Hola que tal".to_string();
        let parse = ClientViewController::parse_privmsg(message);
        assert_eq!(parse[0], "Pedro".to_string());
        assert_eq!(parse[1], " Hola que tal".to_string());
        let message = "Pedro (via &canal1): Buenas".to_string();
        let parse = ClientViewController::parse_privmsg(message);
        assert_eq!(parse[0], "&canal1".to_string());
        assert_eq!(parse[1], "Pedro ".to_string());
        assert_eq!(parse[2], " Buenas".to_string());

        let message = "Pedro (via &canal1): ()()()Buenas".to_string();
        let parse = ClientViewController::parse_privmsg(message);
        assert_eq!(parse[0], "&canal1".to_string());
        assert_eq!(parse[1], "Pedro ".to_string());
        assert_eq!(parse[2], " ()()()Buenas".to_string());
    }
}
