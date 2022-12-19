//! Controller in charge of triggering events related to a CTCP connection
use super::observer::Observer;
use crate::client_app::events::Event;
use gtk::glib;
use std::net::TcpStream;

pub struct CtcpViewController {
    pipe: glib::Sender<Event>,
}

impl CtcpViewController {
    pub fn new(pipe: glib::Sender<Event>) -> CtcpViewController {
        CtcpViewController { pipe }
    }
    pub fn start_ctcp_conn(&mut self, sender: String) {
        match self.pipe.send(Event::NewCTCPConnection(sender)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn new_user_ctcp(&mut self, sender: String, stream: TcpStream) {
        match self
            .pipe
            .send(Event::ReceivedCTCPConnection(sender, stream))
        {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn close_message(&mut self, sender: String) {
        match self.pipe.send(Event::CloseMessageFromCtcp(sender)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn acknowledge(&mut self, sender: String, bytes_read: usize) {
        match self
            .pipe
            .send(Event::AcknowledgeBytesRead(sender, bytes_read.to_string()))
        {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}

impl Observer for CtcpViewController {
    fn on_notify(&mut self, event: String, sender: String) {
        match self.pipe.send(Event::MessageFromCTCP(event, sender)) {
            Ok(()) => println!("Mensaje enviado al pipe"),
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}
