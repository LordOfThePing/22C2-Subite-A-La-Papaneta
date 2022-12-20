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
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn new_user_ctcp(&mut self, sender: String, stream: TcpStream) {
        match self
            .pipe
            .send(Event::ReceivedCTCPConnection(sender, stream))
        {
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn close_message(&mut self, sender: String) {
        match self.pipe.send(Event::CloseMessageFromCtcp(sender)) {
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn acknowledge(&mut self, sender: String, address: String, bytes_read: usize) {
        if self
            .pipe
            .send(Event::AcknowledgeBytesRead(
                sender,
                address,
                bytes_read.to_string(),
            ))
            .is_err()
        {
            println!("Error al enviar al pipe");
        }
    }
    pub fn download_finish(&mut self, sender: String, address: String) {
        match self
            .pipe
            .send(Event::DCCSendDownloadFinished(sender, address))
        {
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn download_failed(&mut self, sender: String, address: String) {
        match self
            .pipe
            .send(Event::DCCSendDownloadFailed(sender, address))
        {
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
    pub fn start_progress_info(
        &mut self,
        receiver: String,
        address: String,
        filename: String,
        filesize: String,
        offset: String,
    ) {
        match self.pipe.send(Event::UiStartProgressWindowForSender(
            receiver, address, filename, filesize, offset,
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

impl Observer for CtcpViewController {
    fn on_notify(&mut self, event: String, sender: String) {
        match self.pipe.send(Event::MessageFromCTCP(event, sender)) {
            Ok(()) => {
                if false {
                    println!("Mensaje enviado al pipe")
                }
            }
            Err(_) => println!("Error al enviar al pipe"),
        }
    }
}
