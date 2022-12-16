use std::net::TcpStream;
use gtk::glib;
use crate::client_app::events::Event;
use super::observer::Observer;

pub struct CtcpViewController {
    pipe: glib::Sender<Event>,
    ctcp_type: CtcpType,
}

pub enum CtcpType {
    Chat,
    Send
}


impl CtcpViewController{
    pub fn new(pipe: glib::Sender<Event>, ctcp_type: CtcpType) -> CtcpViewController{
        CtcpViewController{pipe, ctcp_type}
    }
    pub fn start_ctcp_conn(&mut self, sender: String) {
        match self.pipe.send(Event::NewCTCPConnection(sender)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn new_user_ctcp(&mut self, sender: String, stream: TcpStream) {
        match self.pipe.send(Event::ReceivedCTCPConnection(sender, stream)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn acknowledge(&mut self, sender: String, bytes_read: usize) {
        match self.pipe.send(Event::AcknowledgeBytesRead(sender, bytes_read.to_string())) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}

impl Observer for CtcpViewController {
    fn on_notify(&mut self, event: String, sender:String) {
        let event_to_pipe = match self.ctcp_type {
            CtcpType::Chat => Event::MessageFromCTCP(event, sender),
            CtcpType::Send => Event::FileFromCTCP(event, sender),
        };
        match self.pipe.send(event_to_pipe) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}
