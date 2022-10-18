use gtk::prelude::*;
use gtk::{glib, Align, Application, ApplicationWindow, Button, Entry, Label, Orientation};
use std::sync::{Arc, Mutex};
use tp_papaneta::client;
use tp_papaneta::client_view_controller::*;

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

    let label = Label::builder()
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
    let mut client = client::Client::new();
    let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);

    let pipe_aux = sender;
    let cvc = ClientViewController::new(pipe_aux);
    let cvcarc = Arc::new(Mutex::new(cvc));
    let mut vec = vec![];
    vec.push(cvcarc.clone());
    let arc = Arc::new(Mutex::new(client));
    let aux = arc;
    let button_copy = button.clone();
    let label_copy = label.clone();
    button.connect_clicked(move |_| {
        let mut aux2 = aux.lock().unwrap();
        match &aux2.socket {
            Some(_) => match aux2.write(text_copy.text().to_string()) {
                Ok(()) => {
                    println!("Mensaje enviado")
                }
                Err(_e) => {
                    println!("Error al enviar mensaje")
                }
            },
            None => {
                println!("Conectandose a: {}", text_copy.text());
                match aux2.connect(text_copy.text().to_string()) {
                    Ok(()) => {
                        println!("Conectado exitosamente");
                        label_copy.set_text("Ingrese su mensaje");
                        button_copy.set_label("Enviar");
                        aux2.listen(vec.clone()).unwrap();
                    }
                    Err(e) => {
                        println!("Error en la conexion {}", e)
                    }
                }
            }
        }
    });
    let respuesta_server = Label::builder()
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .label("Respuesta server")
        .build();

    let respuesta_clone = respuesta_server.clone();
    receiver.attach(None, move |msg| {
        match msg {
            Message::UpdateLabel(text) => respuesta_clone.set_text(text.as_str()),
        }
        // Returning false here would close the receiver
        // and have senders fail
        glib::Continue(true)
    });

    let gtk_box = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .build();
    gtk_box.add(&label);
    gtk_box.add(&text);
    gtk_box.add(&button);
    gtk_box.add(&respuesta_server);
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
