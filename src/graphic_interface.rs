use std::borrow::BorrowMut;
use tp_papaneta::client;
use std::io::{stdin, Error};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use gtk::prelude::*;
use gtk::{Align, Application, ApplicationWindow, Button, Entry, Label, Orientation};


fn main() {
    let app = Application::builder()
        .application_id("com.papaneta.irc")
        .build();

    app.connect_activate(on_activate);
    app.run();
}

fn on_activate(app: &Application) {
    let win = ApplicationWindow::builder()
        .application(app)
        .default_width(320)
        .default_height(200)
        .title("Internet Rust Chat")
        .build();

    let label =Label::builder()
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .label("Ingrese la direccion del server")
        .build();
    let text = Entry::builder()
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .editable(true)
        .build();
    let button = Button::builder()
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .label("Conectarse")
        .build();

    let text_copy = text.clone();
    let mut client = client::Client {
        sv_hostname: None,
        socket: None,
    };
    let arc = Arc::new(Mutex::new(client));
    let mut aux = arc.clone();
    button.connect_clicked(move |_| {
        let mut aux2 =  aux.lock().unwrap();
        match &aux2.socket{
            Some(_) => {println!("Ya estas conectado pibe");}
            None => {
                println!("Conectandose a: {}", text_copy.text());
                match aux2.connect(text_copy.text().to_string()){
                    Ok(()) => {println!("Conectado exitosamente")}
                    Err(e) => {println!("Error en la conexion {}",e)}
                }
            }
        }
    });
    let button2 = Button::builder()
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .label("Chequear conexion")
        .build();
    let aux2 = arc.clone();
    button2.connect_clicked(move |_| {
        let mut a =  aux2.lock().unwrap();
        match &a.sv_hostname{
            Some(s) => {println!("Conectado a {}", s);}
            None => {
                println!("Conectadi");

            }
        }
    });
    let gtk_box = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .build();
    gtk_box.add(&label);
    gtk_box.add(&text);
    gtk_box.add(&button);
    gtk_box.add(&button2);
    win.set_child(Some(&gtk_box));

    win.show_all();
}
/*
fn aux() -> Result<(), Error>{
    let address = String::from("127.0.0.1:7878");
    let mut client = client::Client {
        sv_hostname: None,
        socket: None,
    };
    client.connect(address)?;
    let listen_handle = client.listen()?;
    client.write(&mut stdin())?;
    listen_handle.join().unwrap();

    Ok(())
}*/