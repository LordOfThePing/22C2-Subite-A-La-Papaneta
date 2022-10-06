use tp_papaneta::client;
use std::io::{stdin, Error};
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow};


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
    win.show_all(); 
}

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
}