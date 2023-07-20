use gtk::atk::glib::clone;
use gtk::glib::Sender;
use gtk::{gdk, prelude::*, Dialog, Notebook, ScrolledWindow};
use gtk::{
    glib, Application, ApplicationWindow, Builder, Button, ButtonsType, DialogFlags, Entry,
    InputPurpose, Label, ListBox, Menu, MenuItem, MessageDialog, MessageType, Orientation,
    SelectionMode, TextView,
};
use serde_encrypt::shared_key::SharedKey;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};
use tp_papaneta::client_app::client;
use tp_papaneta::client_app::client_view_controller::*;
use tp_papaneta::client_app::ctcp_connection::CtcpInfo;
use tp_papaneta::client_app::ctcp_view_controller::CtcpViewController;
use tp_papaneta::client_app::events::Event;
use tp_papaneta::server_app::utils::tokenizer;
use zip::write::FileOptions;

const DEBUG: bool = true;

pub struct FileToReceive {
    sender_ip: String,
    port: String,
    filename: String,
    filesize: usize,
    offset: Option<usize>,
}
pub struct ProgressDialogInfo {
    window: gtk::MessageDialog,
    is_closed: bool,
    progress_bar: gtk::ProgressBar,
    filesize: f64,
    filename: String,
}

#[allow(unused_assignments)]
fn zip_file(target_file_path: &Path) -> Result<(), ()> {
    println!("Compressing file...");
    let temp_path = Path::new("./temp");
    if !temp_path.exists() && std::fs::create_dir(temp_path).is_err() {
        println!("Couldn't create Temp folder");
        return Err(());
    }

    let file_name = target_file_path.file_name().unwrap();
    let zipped_file_path = String::from("./temp/") + file_name.to_str().unwrap() + ".zip";
    let zipped_file_path = Path::new(&zipped_file_path);

    let zip_file = match std::fs::File::create(zipped_file_path) {
        Ok(f) => f,
        Err(_) => {
            println!("Error creating zipped file");
            return Err(());
        }
    };
    let mut zip = zip::ZipWriter::new(zip_file);
    if zip.add_directory("/", FileOptions::default()).is_err() {
        println!("Error adding dir to zip file");
        return Err(());
    };

    let options = FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);
    if zip
        .start_file(file_name.to_str().unwrap(), options)
        .is_err()
    {
        println!("Error creating file in zipped file");
        return Err(());
    };

    let mut original_file = match std::fs::File::open(target_file_path) {
        Ok(f) => f,
        Err(_) => {
            println!("Error opening target file for compressing");
            return Err(());
        }
    };

    let mut bytes_copied: usize = 0;
    let original_file_size = std::fs::metadata(target_file_path).unwrap().len() as usize;

    while bytes_copied < original_file_size {
        let partition_size = 1000000;
        let remaining_size = (original_file_size - bytes_copied) as usize;
        let buf_size = if partition_size <= remaining_size {
            partition_size
        } else {
            remaining_size
        };

        let mut buf = vec![0u8; buf_size];
        // println!("bufsize {buf_size}");
        match original_file.read(&mut buf) {
            Ok(_) => {
                if zip.write_all(&buf).is_err() {
                    println!("Error while writing zip file");
                    return Err(());
                }
                // println!("bytes copied: {bytes_copied}");
                bytes_copied += buf_size;
            }
            Err(_) => {
                println!("Error reading target file for compressing");
                return Err(());
            }
        }
    }
    Ok(())
}

fn main() {
    let app = Application::builder().build();

    app.connect_startup(|_| load_css());
    app.connect_activate(on_activate);
    app.run();
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    provider
        .load_from_data(include_bytes!("client_app/style.css"))
        .expect("Failed to load CSS");

    gtk::StyleContext::add_provider_for_screen(
        &gdk::Screen::default().expect("Error initializing gtk css provider."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn ctc_request_popup(nickname: &str, ip: &str, port: &str) -> bool {
    let dialog = Dialog::new();
    dialog.set_width_request(300);
    dialog.set_height_request(60);
    let title = "Solicitud CTC entrante";
    dialog.set_title(title);

    let content = format!("{title} de {nickname} ({ip}:{port})");
    let label = gtk::Label::new(Some(&content));
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    vbox.add(&label);
    vbox.set_margin(40);
    vbox.set_halign(gtk::Align::Center);
    vbox.show();

    GtkWindowExt::set_modal(&dialog, true);
    GtkWindowExt::set_resizable(&dialog, false);

    for widget in dialog.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }

    DialogExt::add_button(&dialog, "Aceptar", gtk::ResponseType::Accept)
        .set_halign(gtk::Align::Center);
    DialogExt::add_button(&dialog, "Rechazar", gtk::ResponseType::Reject)
        .set_halign(gtk::Align::Center);

    dialog.show_all();
    let response = dialog.run();
    dialog.hide();

    matches!(response, gtk::ResponseType::Accept)
}

fn resume_request_popup() -> bool {
    let dialog = Dialog::new();
    dialog.set_width_request(300);
    dialog.set_height_request(60);
    let title = "Archivo Existente";
    dialog.set_title(title);

    let content = "Ya existe un archivo con ese nombre, desea continuar la descarga o descargarlo por completo?";
    let label = gtk::Label::new(Some(content));
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    vbox.add(&label);
    vbox.set_margin(40);
    vbox.set_halign(gtk::Align::Center);
    vbox.show();

    GtkWindowExt::set_modal(&dialog, true);
    GtkWindowExt::set_resizable(&dialog, false);

    for widget in dialog.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }

    DialogExt::add_button(
        &dialog,
        "Descargar Contenido Faltante",
        gtk::ResponseType::Accept,
    )
    .set_halign(gtk::Align::Center);
    DialogExt::add_button(
        &dialog,
        "Descargar Archivo Completo",
        gtk::ResponseType::Reject,
    )
    .set_halign(gtk::Align::Center);

    dialog.show_all();
    let response = dialog.run();
    dialog.hide();

    matches!(response, gtk::ResponseType::Accept)
}

fn ctc_file_request_popup(nickname: &str, filename: &str, ip: &str, port: &str) -> bool {
    let dialog = Dialog::new();
    dialog.set_width_request(300);
    dialog.set_height_request(60);
    let title = "Solicitud DCC Send entrante";
    dialog.set_title(title);

    let content =
        format!("{nickname} desea compartir el archivo {filename} contigo. ({ip}:{port})");
    let label = gtk::Label::new(Some(&content));
    let vbox = gtk::Box::new(Orientation::Vertical, 0);
    vbox.add(&label);
    vbox.set_margin(40);
    vbox.set_halign(gtk::Align::Center);
    vbox.show();

    GtkWindowExt::set_modal(&dialog, true);
    GtkWindowExt::set_resizable(&dialog, false);

    for widget in dialog.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }

    DialogExt::add_button(&dialog, "Aceptar", gtk::ResponseType::Accept)
        .set_halign(gtk::Align::Center);
    DialogExt::add_button(&dialog, "Rechazar", gtk::ResponseType::Reject)
        .set_halign(gtk::Align::Center);
    dialog.show_all();
    let response = dialog.run();
    dialog.hide();

    matches!(response, gtk::ResponseType::Accept)
}

fn ctc_answer_popup(has_accepted: bool, nickname: &str) {
    let dialog = Dialog::new();
    dialog.set_width_request(300);
    dialog.set_height_request(30);
    let title = match has_accepted {
        true => "CTC Aceptado".to_string(),
        false => "CTC Rechazado".to_string(),
    };
    let msg = match has_accepted {
        true => format!("{nickname} aceptó tu solicitud de CTC. Puedes verlo clickeando en CTCP."),
        false => format!("{nickname} rechazó tu solicitud de CTC."),
    };

    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    let label = gtk::Label::new(Some(&msg));
    vbox.set_margin(40);
    vbox.set_halign(gtk::Align::Center);
    vbox.add(&label);
    for widget in dialog.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }
    dialog.show_all();
    dialog.set_title(&title);
    // dialog.add(&label);
    GtkWindowExt::set_modal(&dialog, true);
    GtkWindowExt::set_resizable(&dialog, false);
    DialogExt::add_button(&dialog, "Ok", gtk::ResponseType::Ok);
    dialog.run();
    dialog.close();
}

fn dcc_send_answer_popup(has_accepted: bool, nickname: &str) {
    let dialog = Dialog::new();
    dialog.set_width_request(300);
    dialog.set_height_request(30);
    let title = match has_accepted {
        true => "DCC Send Aceptado".to_string(),
        false => "DCC Send Rechazado".to_string(),
    };
    let msg = match has_accepted {
        true => format!("{nickname} aceptó tu solicitud de DCC Send."),
        false => format!("{nickname} rechazó tu solicitud de DCC Send."),
    };

    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    let label = gtk::Label::new(Some(&msg));
    vbox.set_margin(40);
    vbox.set_halign(gtk::Align::Center);
    vbox.add(&label);
    for widget in dialog.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }
    vbox.show_all();
    dialog.set_title(&title);
    // dialog.add(&label);
    GtkWindowExt::set_modal(&dialog, true);
    GtkWindowExt::set_resizable(&dialog, false);
    DialogExt::add_button(&dialog, "Ok", gtk::ResponseType::Ok);
    dialog.run();
    dialog.close();
}

fn on_activate(app: &Application) {

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Internet Rust Chat")
        .default_width(350)
        .default_height(70)
        .resizable(false)
        .build();

    let glade_src_main_box = include_str!("client_app/main_box.glade");
    let builder_main_box = Builder::from_string(glade_src_main_box);
    let main_box: gtk::Box = builder_main_box
        .object("mainbox")
        .expect("Couldn't get main_box");
    main_box.show();
    window.add(&main_box);

    let glade_src_main = include_str!("client_app/main.glade");
    let builder = Builder::from_string(glade_src_main);
    let chat_box: gtk::Box = builder.object("chatbox").expect("Couldn't get chat_box");
    let send: Button = builder.object("boton1").expect("Couldn't get sendbutton");
    let textview: TextView = builder.object("chat1").expect("Couldn't get chat1");
    let entrybox: Entry = builder.object("entry1").expect("Couldn't get entry1");
    let label_usuarios_channel: Label = builder
        .object("labelusuarioschannel")
        .expect("Couldn't get label");
    let list_box_usuarios: ListBox = builder
        .object("listusuarios")
        .expect("Couldn't get listusuarios");
    let channels: Button = builder
        .object("canalesbutton")
        .expect("Couldn't get canalesbutton");
    let server: Button = builder
        .object("serverbutton")
        .expect("Couldn't get serverbutton");
    // let ctcp_msg1: Button = builder
    //     .object("ctcpmsgbutton")
    //     .expect("Couldn't get ctcpbutton");
    let ctcp_dcc_container: gtk::Box = builder
        .object("ctcpdcccontainer")
        .expect("Couldn't get ctcpdcccontainer");
    // let dcc_send1: Button = builder
    //     .object("dccsendbutton")
    //     .expect("Couldn't get dccsendbutton");
    let list_box_canales: ListBox = builder
        .object("listcanales")
        .expect("Couldn't get listcanales");
    let list_box_ctcp: ListBox = builder
        .object("listctcp")
        .expect("Couldn't get listcanales");
    let notebook: Notebook = builder.object("notebook").expect("Couldn't get notebook");
    let tab1: ScrolledWindow = builder
        .object("channel-container")
        .expect("Couldn't get cc");
    let tab2: ScrolledWindow = builder.object("ctcp-container").expect("Couldn't get ctcp");
    let label = gtk::Label::new(Some("Canales"));
    let tab = gtk::Box::new(Orientation::Horizontal, 0);
    tab.pack_start(&label, false, false, 0);
    tab.show_all();
    notebook.append_page(&tab1, Some(&tab));
    let label = gtk::Label::new(Some("CTCP"));
    let tab = gtk::Box::new(Orientation::Horizontal, 0);
    tab.pack_start(&label, false, false, 0);
    tab.show_all();
    notebook.append_page(&tab2, Some(&tab));

    chat_box.hide();
    main_box.add(&chat_box);
    let glade_src_login = include_str!("client_app/login_box.glade");
    let builder_sv = Builder::from_string(glade_src_login);
    let login_box: gtk::Box = builder_sv
        .object("loginbox")
        .expect("Couldn't get server_box");

    let login_button: Button = builder_sv
        .object("loginentrarbutton")
        .expect("Couldn't get button");
    let nickname_entry: Entry = builder_sv
        .object("loginnickentry")
        .expect("Couldn't get entry");
    let pass_entry: Entry = builder_sv
        .object("loginpassentry")
        .expect("Couldn't get entry");
    let realname_entry: Entry = builder_sv
        .object("realnameentry1")
        .expect("Couldn't get entry");
    pass_entry.set_input_purpose(InputPurpose::Password);
    //login_box.set_widget_(name)
    login_box.hide();
    main_box.add(&login_box);

    let glade_src_connect_sv = include_str!("client_app/server_connect.glade");
    let builder_sv = Builder::from_string(glade_src_connect_sv);
    let connect_box: gtk::Box = builder_sv
        .object("serverbox")
        .expect("Couldn't get server_box");
    let connect_button: Button = builder_sv
        .object("connectbutton")
        .expect("Couldn't get button");
    let puerto_entry: Entry = builder_sv
        .object("puertoentry")
        .expect("Couldn't get puertoentry");
    let ip_entry: Entry = builder_sv
        .object("ipentry")
        .expect("Couldn't get puertoentry");
    puerto_entry.set_text("7878");
    ip_entry.set_text("localhost");

    connect_box.show_all();
    main_box.add(&connect_box);

    let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);

    let pipe_aux = sender.clone();
    let entry_clone = entrybox.clone();
    send.connect_clicked(move |_| {
        pipe_aux
            .send(Event::UiSendMessageButtonClicked(
                entry_clone.text().to_string(),
            ))
            .unwrap();
    });
    let pipe_aux = sender.clone();
    connect_button.connect_clicked(move |_| {
        let server = format!(
            "{}:{}",
            ip_entry.clone().text(),
            puerto_entry.clone().text()
        );
        pipe_aux
            .send(Event::UiConnectButtonClicked(server))
            .unwrap();
    });
    let pipe_aux = sender.clone();
    channels.connect_clicked(move |_| {
        pipe_aux.send(Event::UiShowChannelsButtonClicked).unwrap();
    });
    let pipe_aux = sender.clone();
    server.connect_clicked(move |_| {
        pipe_aux.send(Event::UiServerButtonClicked).unwrap();
    });
    // let pipe_aux = sender.clone();
    // ctcp_msg.connect_clicked(move |_| {
    //     pipe_aux.send(Event::UiCTCPButtonClicked).unwrap();
    // });

    // let pipe_aux = sender.clone();
    // dcc_send.connect_clicked(move |_| {
    //     pipe_aux.send(Event::UiDCCSendButtonClicked).unwrap();
    // });

    if DEBUG {
        connect_button.clicked();
    }

    let pipe_aux = sender.clone();

    if DEBUG {
        nickname_entry.set_text("Pedro");
        pass_entry.set_text("p");
        realname_entry.set_text("ped");
    }
    login_button.connect_clicked(move |_| {
        pipe_aux
            .send(Event::UiLoginButtonClicked(
                nickname_entry.clone().text().to_string(),
                pass_entry.clone().text().to_string(),
                realname_entry.clone().text().to_string(),
            ))
            .unwrap();
    });
    if DEBUG {
        login_button.clicked();
    }

    let pipe_aux = sender.clone();
    let mut client = client::Client::new();
    let cvc = ClientViewController::new(pipe_aux);
    let cvcarc = Arc::new(Mutex::new(cvc));

    let connect_box_clone = connect_box;
    let chat_box_clone = chat_box;
    let login_box_clone = login_box;
    let respuesta_clone = textview;
    let entry_clone = entrybox;
    let pipe_aux = sender.clone();
    let list_box_canales_clone = list_box_canales;
    let list_box_ctcp_clone = list_box_ctcp;
    let list_box_usuarios_clone = list_box_usuarios;
    let label_usuarios_clone = label_usuarios_channel;
    let mut currchannel: String = String::from("");
    let mut currctcp: String = String::from("");
    let window_clone = window.clone();
    let mut channels: Vec<String> = vec![];
    let mut boolean_sender_hmap: HashMap<String, mpsc::Sender<bool>> = HashMap::new();
    let mut dcc_answer_sender_hmap: HashMap<String, mpsc::Sender<client::DCCAnswerType>> =
        HashMap::new();
    let shared_key = SharedKey::new([60,  141,  135, 42,  103, 
                                           15,  218,  232, 41,  4, 
                                           168, 223,  40,  121, 142, 
                                           241, 147,  70,  233, 81, 
                                           166, 17,   141, 108, 65, 
                                           96,  100,  237, 30,  118, 
                                           200, 142]);

    let mut pending_files: HashMap<String, FileToReceive> = HashMap::new();
    let mut download_progress: HashMap<CtcpInfo, ProgressDialogInfo> = HashMap::new();
    let dcc_ctcp_button = create_ctcp_dcc_button(pipe_aux.clone());
    ctcp_dcc_container.add(&dcc_ctcp_button);
    receiver.attach(None, move |msg| {
        match msg {
            Event::MessageFromServer(text) => {
                if currchannel == String::new() && currctcp == String::new() {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    let st = format!("\n{}", text);
                    buf.insert(&mut end, &st);
                } else {
                    //Podria guardarse en un log.
                }
            }
            Event::UiConnectButtonClicked(sv) => match client.connect(sv) {
                Ok(()) => {
                    println!("Conectado exitosamente");
                    connect_box_clone.hide();
                    login_box_clone.show_all();
                }
                Err(e) => {
                    create_error_message(&window_clone, &e.to_string());
                }
            },
            Event::UiSendMessageButtonClicked(message) => {
                if !message.is_empty() {
                    entry_clone.set_text("");
                    if currchannel == String::new() && currctcp == String::new(){
                        pipe_aux
                            .send(Event::UiSendMessageToServer(message))
                            .unwrap();
                    } else if currchannel != String::new(){
                        pipe_aux
                            .send(Event::UiSendMessageToChannel(currchannel.clone(), message))
                            .unwrap();
                    }else{
                        pipe_aux
                            .send(Event::UiSendMessageToCTCP(currctcp.clone(), message))
                            .unwrap();
                    }
                }
            }
            Event::UiLoginButtonClicked(nickname, password, realname) => {
                match client.set_password(password) {
                    Ok(_) => match client.set_nickname(nickname) {
                        Ok(_) => match client.set_username(realname) {
                            Ok(_) => {
                                login_box_clone.hide();
                                chat_box_clone.show_all();
                                client.listen(cvcarc.clone()).unwrap();
                            }
                            Err(e) => {
                                create_error_message(&window_clone, &e.to_string());
                            }
                        },
                        Err(e) => {
                            create_error_message(&window_clone, &e.to_string());
                        }
                    },
                    Err(e) => {
                        println!("NOOK: {:?}", e);
                    }
                }
            }
            Event::UiShowChannelsButtonClicked => {
                //Mandar mensaje LIST y esperar hasta recibir RPL_END, ahi se abre la ventana y se muestra.
                client.write(String::from("LIST")).unwrap();
            }
            Event::ListStartMessage => {
                channels.clear();
            }
            Event::ListItemMessage(channel) => {
                channels.push(channel);
            }
            Event::ListEndMessage => {
                //ref
                create_channel_list(&window_clone, &channels);
            }
            Event::NoTopicMessage(channel) => {
                if !client.is_in_channel(channel.clone()) && client.is_trying_to_join_channel(channel.clone()) {
                    //Si el nombre del channel es mayor a 8 letras acortamos y ponemos el completo en tooltip
                    client.remove_trying_to_join_channel(channel.clone());
                    client.join_channel(channel.clone());
                    let botoncanal = create_channel_button(channel, pipe_aux.clone());
                    botoncanal.set_widget_name("msg-source-bnt");
                    list_box_canales_clone.add(&botoncanal);
                }
            }
            Event::UiPartChannelButtonClicked(channel) => {
                let idx = client.index_of_channel(channel.clone()).unwrap();
                for (idx2, widgent) in list_box_canales_clone.children().into_iter().enumerate() {
                    if idx == (idx2 as i32) {
                        list_box_canales_clone.remove(&widgent);
                        break;
                    }
                }
                client.part_channel(idx as usize);
                let message = format!("PART {}", channel);
                client.write(message).unwrap();
                match pipe_aux.send(Event::UiServerButtonClicked) {
                    Ok(()) => if false { println!("Mensaje enviado al pipe")},
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            Event::KickMessageFromServer(channel) => {
                let idx = client.index_of_channel(channel).unwrap();
                for (idx2, widgent) in list_box_canales_clone.children().into_iter().enumerate() {
                    if idx == (idx2 as i32) {
                        list_box_canales_clone.remove(&widgent);
                        break;
                    }
                }
                client.part_channel(idx as usize);
                match pipe_aux.send(Event::UiServerButtonClicked) {
                    Ok(()) => if false { println!("Mensaje enviado al pipe")},
                    Err(_) => println!("Error al enviar al pipe"),
                }
            }
            Event::UiNamesChannelButtonClicked(channel) => {
                if currchannel != channel {
                    match pipe_aux.send(Event::MessageChannelButtonClicked(channel.clone())) {
                        Ok(()) => if false { println!("Mensaje enviado al pipe")},
                        Err(_) => println!("Error al enviar al pipe"),
                    }
                }
                let message = format!("NAMES {}", channel);
                client.write(message).unwrap();
            }
            Event::NamesMessage(channel, users) => {
                if channel == currchannel {
                    let tooltiptext = format!("Usuarios en {}", channel);
                    label_usuarios_clone.set_tooltip_text(Some(tooltiptext.as_str()));
                    if channel.len() > 8 {
                        let channel_aux = &channel[..7];
                        let a = format! {"{}..", channel_aux};
                        label_usuarios_clone.set_label(a.as_str());
                    } else {
                        label_usuarios_clone.set_label(channel.as_str());
                    }
                    for widget in list_box_usuarios_clone.children() {
                        list_box_usuarios_clone.remove(&widget);
                    }
                    println!("{}", &users);
                    let v: Vec<&str> = users.split(' ').collect();
                    println!("{:?}", v);
                    for user in v {
                        if !user.is_empty() {
                            let label = gtk::Label::new(Some(""));
                            if user.len() > 8 {
                                let user_aux = &user[..7];
                                let a = format! {"{}..", user_aux};
                                label.set_label(a.as_str());
                                label.set_tooltip_text(Some(user));
                            } else {
                                label.set_label(user);
                            }

                            label.show();
                            list_box_usuarios_clone.add(&label);
                        }
                    }
                } else {
                    let respuesta = format!("Usuarios en {} : {}", channel, users);
                    match pipe_aux.send(Event::MessageFromServer(respuesta)) {
                        Ok(()) => if false { println!("Mensaje enviado al pipe")},
                        Err(_) => println!("Error al enviar al pipe"),
                    }
                }
            }
            Event::MessageChannelButtonClicked(channel) => {
                currchannel = channel.clone();
                currctcp = String::from("");
                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                let vec = client.get_log_from_channel(channel).unwrap();
                let mut text: String = String::new();
                for message in vec {
                    text = format!("{} \n {}", text, message);
                }
                buf.set_text(text.as_str());
            }
            Event::MessageFromChannel(user, channel, message) => {
                let st = format!("\n{}:{}", user, message);
                client.add_log_to_channel(channel.clone(), st);
                if currchannel == channel {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    let st = format!("\n{}:{}", user, message);
                    buf.insert(&mut end, &st);
                } else if currchannel == String::new() {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    let st = format!("\n{} (via {}):{}", user, channel, message);
                    buf.insert(&mut end, &st);
                } else {
                    //Si el mensaje no es del channel actual no lo mostramos, podriamos guardarlo en un log
                }
            }
            Event::MessageFromUser(user, message) => {
                if currchannel == String::new() {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    let st = format!("\n{}:{}", user, message);
                    buf.insert(&mut end, &st);
                } else {
                    //Podria guardarse en un log.
                }
            }
            Event::UiSendMessageToServer(message) => {
                let message_command = parse_client_message(message);
                match message_command[0].as_str() {
                    "QUIT" => {
                        let message = match message_command.len() {
                            1 => message_command[0].clone(),
                            _ => {
                                format!("{} {}", message_command[0], message_command[1])
                            }
                        };

                        client.write(message).unwrap();
                        window_clone.close();
                    }
                    "JOIN" => {
                        let message = match message_command.len() {
                            1 => message_command[0].clone(),
                            _ => {
                                let idx = message_command[1].find(' ');
                                println!("{:?}",&message_command[1]);
                                match idx{
                                    Some(i) => {
                                        let desc = &message_command[1].as_str()[..i];
                                        println!("{:?}",desc);
                                        let channels_to_join = tokenizer(desc.to_string(), ',');
                                        for channel in channels_to_join {
                                            client.add_trying_to_join_channel(channel);
                                        }
                                    }
                                    None => {
                                        let channels_to_join = tokenizer(message_command[1].clone(), ',');
                                        for channel in channels_to_join {
                                            client.add_trying_to_join_channel(channel);
                                        }

                                    }
                                }
                                println!("{} {}", &message_command[0], &message_command[1]);
                                format!("{} {}", message_command[0], message_command[1])
                            }
                        };
                        match client.write(message.clone()) {
                            Ok(()) => {
                                println!("Mensaje enviado");
                                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                                let (_start, mut end) = buf.bounds();
                                let st = format!("\n --> {}", message);
                                buf.insert(&mut end, &st);
                            }
                            Err(_e) => {
                                println!("Error al enviar mensaje");
                            }
                        }


                    }
                    "PART" => {
                        let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                        let (_start, mut end) = buf.bounds();
                        let st =
                            String::from("\n [UI] No se puede usar comando PART desde terminal");
                        buf.insert(&mut end, &st);
                    }
                    _ => {
                        let mensaje = if message_command.len() > 1 {
                            format!("{} {}", message_command[0], message_command[1])
                        } else {
                            message_command[0].clone()
                        };
                        match client.write(mensaje.clone()) {
                            Ok(()) => {
                                println!("Mensaje enviado");
                                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                                let (_start, mut end) = buf.bounds();
                                let st = format!("\n --> {}", mensaje);
                                buf.insert(&mut end, &st);
                            }
                            Err(_e) => {
                                println!("Error al enviar mensaje");
                            }
                        }
                    }
                }
            }
            Event::UiSendMessageToChannel(channel, message) => {
                let mensaje = format!("PRIVMSG {} :{}", channel, message);
                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                let (_start, mut end) = buf.bounds();
                let st = format!("\n --> {}", message);
                client.add_log_to_channel(channel, st.clone());
                buf.insert(&mut end, &st);
                client.write(mensaje).unwrap();
            }
            Event::UiServerButtonClicked => {
                currchannel = String::from("");
                currctcp = String::from("");
                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                buf.set_text("");
                label_usuarios_clone.set_label("Usuarios");
                for widget in list_box_usuarios_clone.children() {
                    list_box_usuarios_clone.remove(&widget);
                }
            },
            Event::CouldntJoinChannelMessage(channel, reason) => {
                client.remove_trying_to_join_channel(channel);
                if currchannel == String::new() {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    let st = format!("\n{}", reason);
                    buf.insert(&mut end, &st);
                } else {
                    //Podria guardarse en un log.
                }
            },
            Event::ConnectionError => {
                window_clone.close();
            },
            Event::UiStartCTCPWith(user, ip, port) => {
                let l : u8 = 1;
                let c = l as char;
                if client.index_of_ctcp(user.clone()).is_some(){
                    create_error_message(&window_clone, &("Ya está chateando con la persona.".to_string()));
                }else{
                    //Validar si existe.
                    let ctcp = CtcpViewController::new(pipe_aux.clone());
                    let (sender, receiver): (mpsc::Sender<bool>, Receiver<bool>)  = mpsc::channel();
                    boolean_sender_hmap.insert(user.clone(), sender);
                    client.start_ctcp_chat(user.clone(), port.clone(), Arc::new(Mutex::new(ctcp)), receiver);
                    let msg = format!{"PRIVMSG {} :{}DCC CHAT chat {} {}{}", user, c, ip, port, c};
                    if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}
                }
            },
            Event::CTCConnectionAccepted(nickname) => {
                ctc_answer_popup(true, &nickname);
                match boolean_sender_hmap.remove(&nickname){
                    Some(sender) => {
                        if sender.send(true).is_err(){
                            println!("Channel error in event: CTCConnectionAccepted");
                        };
                    },
                    None => {println!("Sender not found for user {nickname}");}
                }
            },
            Event::CTCConnectionRejected(nickname) => {
                ctc_answer_popup(false, &nickname);
                match boolean_sender_hmap.remove(&nickname){
                    Some(sender) => {
                        if sender.send(false).is_err(){
                            println!("Channel error in event: CTCConnectionRejected");
                        };
                    },
                    None => {println!("Sender not found for user {nickname}");}
                }
            },
            Event::DCCSendConnectionAccepted(nickname, filename, port, resume_offset) => {
                if let Some(off) = resume_offset{
                    let msg = format!("PRIVMSG {nickname} :{}DCC ACCEPT {} {} {off}{}", 
                        1 as char,
                        filename.unwrap(),
                        port.unwrap(),
                        1 as char);
                    if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}    
                }
                match dcc_answer_sender_hmap.remove(&nickname){
                    Some(sender) => {
                        if sender.send(client::DCCAnswerType::ACCEPTED(resume_offset)).is_err(){
                            println!("Channel error in event: DCCSendConnectionAccepted");
                        };
                    },
                    None => {println!("Sender not found for user {nickname}");}
                }
                //dcc_send_answer_popup(true, &nickname);
            },
            Event::DCCSendConnectionRejected(nickname) => {
                dcc_send_answer_popup(false, &nickname);
                match boolean_sender_hmap.remove(&nickname){
                    Some(sender) => {
                        if sender.send(false).is_err(){
                            println!("Channel error in event: DCCSendConnectionRejected");
                        };
                    },
                    None => {println!("Sender not found for user {nickname}");}
                }
            },
            Event::MessageFromCTCP(message, user) =>{
                let st = format!("\n{}:{}", user,message);
                client.add_log_to_ctcp(user.clone(), st.clone());
                if currctcp == user {
                    let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                    let (_start, mut end) = buf.bounds();
                    buf.insert(&mut end, &st);
                }
            },
            Event::MessageToStartDCCChat(user, ip, port) =>{
                if ctc_request_popup(&user, &ip, &port) {
                    //Pone q si
                    let address = format!("{}:{}", ip, port);
                    let ctcp = CtcpViewController::new(pipe_aux.clone());
                    client.connect_to_ctcp_chat(user, address,Arc::new(Mutex::new(ctcp)));
                } else {
                    let msg = format!("PRIVMSG {user} :{}REJECT CTC CHAT{}", 1 as char, 1 as char);
                    if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}
                }
            },
            Event::MessageToStartDCCSend(user, filename, ip, port, mut filesize) => {
                //Acepta la transferencia
                if ctc_file_request_popup(&user, &filename, &ip, &port) {
                    //Si el archivo ya existe
                    let path_str = "./Downloads/".to_string() + &filename;
                    let path = std::path::Path::new(&path_str);
                    if let Ok(metadata) = std::fs::metadata(path.as_os_str()){
                        if resume_request_popup(){
                            let msg = format!("PRIVMSG {user} :{}DCC RESUME {filename} {port} {}{}", 
                                1 as char,
                                metadata.len(),
                                1 as char);
                            if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}
                            filesize.pop();
                            let file_info = FileToReceive{
                                sender_ip: ip.clone(),
                                port: port.clone(),
                                filename,
                                filesize: filesize.parse::<usize>().unwrap(),
                                offset: Some(metadata.len() as usize),
                            };
                            pending_files.insert(user, file_info);
                        } else {
                            //Si queremos descargar el archivo de nuevo, borramos el viejo.
                            filesize.pop();
                            let pb = create_download_progress_popup((&window_clone,pipe_aux.clone()),user.clone(),filesize.clone(),
                                                                    String::from("0"),filename.clone(), format!("{ip}:{port}"),"Descargando archivo de".to_string());
                            let ctcp_info = CtcpInfo::new(user.clone(), format!("{ip}:{port}"));
                            download_progress.insert(ctcp_info, pb);
                            connect_to_ctcp_send_wrapper(
                                user, 
                                &ip, 
                                &port,
                                pipe_aux.clone(), 
                                &mut client, 
                                (filename, filesize), 
                                None, 
                                shared_key.clone()
                            );
                        }
                    //El archivo todavía no existe
                    } else {
                        filesize.pop();
                        let pb = create_download_progress_popup((&window_clone,pipe_aux.clone()),user.clone(),filesize.clone(),
                                                                String::from("0"),filename.clone(), format!("{ip}:{port}"), "Descargando archivo de".to_string());
                        let ctcp_info = CtcpInfo::new(user.clone(), format!("{ip}:{port}"));
                        download_progress.insert(ctcp_info, pb);
                        connect_to_ctcp_send_wrapper(
                            user, 
                            &ip, 
                            &port,
                            pipe_aux.clone(), 
                            &mut client, 
                            (filename, filesize), 
                            None, 
                            shared_key.clone()
                        );
                    }
                    //Address offset filesize filename user
                //Rechaza la transferencia
                } else {
                    let msg = format!("PRIVMSG {user} :{}REJECT DCC SEND{}", 1 as char, 1 as char);
                    if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}
                }
            },

            Event::DCCResumeAccepted(user, filename) =>{
                if let Some(file_data) = pending_files.remove(&user){
                    if filename == file_data.filename{
                        let pb = create_download_progress_popup((&window_clone, pipe_aux.clone()),
                                                                user.clone(), file_data.filesize.clone().to_string(),
                                                                file_data.offset.unwrap().to_string(),
                                                                filename.clone(),
                                                                format!("{}:{}", file_data.sender_ip, file_data.port), "Descargando archivo de".to_string());
                        let ctcp_info = CtcpInfo::new(user.clone(), format!("{}:{}", file_data.sender_ip, file_data.port));
                        download_progress.insert(ctcp_info, pb);
                        connect_to_ctcp_send_wrapper(
                            user, 
                            &file_data.sender_ip, 
                            &file_data.port,
                            pipe_aux.clone(), 
                            &mut client, 
                            (filename, file_data.filesize.to_string()), 
                            file_data.offset, 
                            shared_key.clone()
                        );
                    }
                }
            },
            Event::UiSendMessageToCTCP(user, message) => {
                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                let (_start, mut end) = buf.bounds();
                let st = format!("\n --> {}", message);
                client.add_log_to_ctcp(user.clone(), st.clone());
                buf.insert(&mut end, &st);
                if let Err(e) = client.write_to_ctcp(user, message){
                    println!("Error in writing CTCP: {e}"); 
                }
            },
            Event::UiCTCPButtonClicked => {
                create_ctcp_popup(&window_clone, sender.clone());
            },
            Event::UiDCCSendButtonClicked => {
                create_dcc_send_popup(&window_clone, sender.clone());
            },
            Event::NewCTCPConnection(conn_name) => {
                let boton_ctcp = create_ctcp_button(conn_name, pipe_aux.clone());
                list_box_ctcp_clone.add(&boton_ctcp);
            },
            Event::MessageCTCPButtonClicked(ctcp_name) => {
                currctcp = ctcp_name.clone();
                currchannel = String::from("");
                let buf = respuesta_clone.buffer().expect("Couldn't get buffer");
                let vec = client.get_log_from_ctcp(ctcp_name).unwrap();
                let mut text: String = String::new();
                for message in vec {
                    text = format!("{} \n {}", text, message);
                }
                buf.set_text(text.as_str());
                label_usuarios_clone.set_label("Usuarios");
                for widget in list_box_usuarios_clone.children() {
                    list_box_usuarios_clone.remove(&widget);
                }
            },
            Event::ReceivedCTCPConnection(sender, stream) => {
                client.add_new_ctcp_connection(sender, Arc::new(Mutex::new(stream)));
            },
            Event::UiCloseCTCPButtonClicked(user) => {
                //Sacar al ctcp del map, eliminar boton.
                let idx = client.index_of_ctcp(user.clone()).unwrap();
                for (idx2, widgent) in list_box_ctcp_clone.children().into_iter().enumerate() {
                    if idx == (idx2 as i32) {
                        list_box_ctcp_clone.remove(&widgent);
                        break;
                    }
                }
                if currctcp == user{
                    match pipe_aux.send(Event::UiServerButtonClicked) {
                        Ok(()) => if false { println!("Mensaje enviado al pipe")},
                        Err(_) => println!("Error al enviar al pipe"),
                    }
                }
                client.close_ctcp_connection(user.clone());
                client.remove_ctcp_connection(user);
            },
            Event::CloseMessageFromCtcp(user) => {
                //Sacar al ctcp del map, eliminar boton.
                let idx = client.index_of_ctcp(user.clone()).unwrap();
                for (idx2, widgent) in list_box_ctcp_clone.children().into_iter().enumerate() {
                    if idx == (idx2 as i32) {
                        list_box_ctcp_clone.remove(&widgent);
                        break;
                    }
                }
                if currctcp == user{
                    match pipe_aux.send(Event::UiServerButtonClicked) {
                        Ok(()) => if false { println!("Mensaje enviado al pipe")},
                        Err(_) => println!("Error al enviar al pipe"),
                    }
                }
                client.remove_ctcp_connection(user);
            }
            Event::UiStartDCCSendWith(user, ip, port, mut filename, compress) => {
                let l : u8 = 1;
                let c = l as char;
                if compress {
                    let filepath = std::path::Path::new(&filename);
                    match zip_file(filepath){
                        Ok(_) => {
                            let fname = filepath.file_name().unwrap().to_string_lossy();
                            let zipped_file_string = "./temp/".to_string() + &fname + ".zip";
                            filename = std::path::Path::new(&zipped_file_string).to_string_lossy().to_string();
                        },
                        Err(_) => {
                            return glib::Continue(true);
                        }
                    }
                }
                //Validar si existe.
                if let Ok(metadata) = std::fs::metadata(&filename){
                    let (sender, receiver):
                        (mpsc::Sender<client::DCCAnswerType>, Receiver<client::DCCAnswerType>) = mpsc::channel();

                    dcc_answer_sender_hmap.insert(user.clone(), sender);
                    let ctcp = CtcpViewController::new(pipe_aux.clone());
                    println!("Size for {filename} is {} -> {}", metadata.len(), (metadata.len() as usize));
                    client.start_ctcp_send(
                        port.clone(),
                        (filename.clone(),metadata.len() as usize),
                        Arc::new(Mutex::new(ctcp)),
                        receiver,
                        compress,
                        user.clone(), 
                        shared_key.clone()
                    );
                    let filepath = PathBuf::from(filename);
                    let file_aux = filepath.file_name().unwrap().to_string_lossy();
                    let msg = format!{"PRIVMSG {} :{}DCC SEND {} {} {} {}{}", user, c, file_aux, ip, port, metadata.len(), c};
                    if let Err(e) = client.write(msg) {println!("Error on Write: {e}");}
                } else {
                    println!("File doesn't exist");
                }
            },
            Event::AcknowledgeBytesRead(user, address, bytes_read) => {
                //Aca podriamos actualizar un popup sobre la cantidad de bytes enviados, etc.
                let ctcpinfo = CtcpInfo::new(user, address);
                match download_progress.get(&ctcpinfo){
                    None => {
                        println!("Se cerro la ventana");
                    }
                    Some(pb) => {
                        if !pb.is_closed{
                            let fract = pb.progress_bar.fraction();
                            let sum = f64::from(bytes_read.parse::<i32>().unwrap()) / pb.filesize;
                            pb.progress_bar.set_fraction(fract+sum);
                        }
                    }
                }
            },
            Event::UiCloseProgressWindow(user, address) => {
                let ctcpinfo = CtcpInfo::new(user, address);
                match download_progress.get_mut(&ctcpinfo){
                    None => {
                        println!("Se cerro la ventana");
                    }
                    Some(mut pb) => {
                        pb.is_closed = true;
                    }
                }
            },
            Event::DCCSendDownloadFinished(user, address) => {
                let ctcpinfo = CtcpInfo::new(user, address);
                if let Some(progress_info) = download_progress.remove(&ctcpinfo){
                    if !progress_info.is_closed{
                        progress_info.window.close();
                    }
                    create_popup(&window_clone,
                                    &format!("Se terminó la descarga del archivo {}", progress_info.filename));
                 }
            },
            Event::DCCSendDownloadFailed(user, address) => {
                let ctcpinfo = CtcpInfo::new(user, address);
                if let Some(progress_info) = download_progress.remove(&ctcpinfo){
                    if !progress_info.is_closed{
                        progress_info.window.close();
                    }
                    create_error_message(&window_clone,
                                            &format!("Hubo un error en la descarga del archivo {}", progress_info.filename));
                }
            },
            Event::UiStartProgressWindowForSender(user, address, filename, filesize, offset) => {
                let pb = create_download_progress_popup((&window_clone, pipe_aux.clone()),
                                                        user.clone(), filesize,
                                                        offset,
                                                        filename,
                                                        address.clone(), "Enviando archivo a".to_string());
                let ctcp_info = CtcpInfo::new(user, address);
                download_progress.insert(ctcp_info, pb);
            }
        }
        // Returning false here would close the receiver
        // and have senders fail
        glib::Continue(true)
    });
    window.show();
}

fn connect_to_ctcp_send_wrapper(
    nickname: String,
    ip: &str,
    port: &str,
    pipe: Sender<Event>,
    client: &mut client::Client,
    file_name_and_size: (String, String),
    resume_offset: Option<usize>,
    shared_key: SharedKey
) {
    let address = format!("{}:{}", ip, port);
    let ctcp = CtcpViewController::new(pipe);
    if resume_offset.is_none() {
        let msg = format!(
            "PRIVMSG {nickname} :{}ACCEPT DCC SEND{}",
            1 as char, 1 as char
        );
        if let Err(e) = client.write(msg) {
            println!("Error on Write: {e}");
        }
    }
    client.connect_to_ctcp_send(
        nickname,
        address,
        file_name_and_size.0,
        file_name_and_size.1,
        Arc::new(Mutex::new(ctcp)),
        resume_offset,
        shared_key
    );
}

fn create_channel_button(channel: String, pipe: glib::Sender<Event>) -> gtk::MenuButton {
    let botoncanal = gtk::MenuButton::new();
    if channel.len() > 11 {
        let channel_aux = &channel.as_str()[..9];
        let a = format! {"{}..", channel_aux};
        botoncanal.set_label(a.as_str());
        botoncanal.set_tooltip_text(Some(channel.clone().as_str()));
    } else {
        botoncanal.set_label(channel.as_str());
    }

    let menu = Menu::new();
    let message = MenuItem::with_label("Message");
    let part = MenuItem::with_label("Part");
    let names = MenuItem::with_label("Names");
    let channel_aux = channel.clone();
    let pipe_aux2 = pipe.clone();
    message.connect_activate(move |_| {
        pipe_aux2
            .send(Event::MessageChannelButtonClicked(channel_aux.clone()))
            .unwrap();
    });
    let pipe_aux2 = pipe.clone();
    let channel_aux = channel.clone();
    names.connect_activate(move |_| {
        pipe_aux2
            .send(Event::UiNamesChannelButtonClicked(channel_aux.clone()))
            .unwrap();
    });
    let pipe_aux2 = pipe;
    part.connect_activate(move |_| {
        pipe_aux2
            .send(Event::UiPartChannelButtonClicked(channel.clone()))
            .unwrap();
    });

    message.show();
    part.show();
    names.show();
    menu.show();
    menu.append(&message);
    menu.append(&names);
    menu.append(&part);
    botoncanal.set_popup(Some(&menu));
    botoncanal.show();
    botoncanal
}

fn create_ctcp_dcc_button(pipe: glib::Sender<Event>) -> gtk::MenuButton {
    let boton_ppal = gtk::MenuButton::new();
    boton_ppal.set_label("CTCP / DCC");
    boton_ppal.set_width_request(160);

    let menu = Menu::new();
    menu.set_width_request(160);
    let message = MenuItem::with_label("Mensaje");
    let file = MenuItem::with_label("Archivo");

    let pipe_aux2 = pipe.clone();
    message.connect_activate(move |_| {
        pipe_aux2.send(Event::UiCTCPButtonClicked).unwrap();
    });
    let pipe_aux2 = pipe;
    file.connect_activate(move |_| {
        pipe_aux2.send(Event::UiDCCSendButtonClicked).unwrap();
    });

    message.show();
    file.show();
    menu.show();
    menu.append(&message);
    menu.append(&file);
    boton_ppal.set_popup(Some(&menu));
    boton_ppal.show();
    boton_ppal
}

fn create_ctcp_button(ctcp_conn_name: String, pipe: glib::Sender<Event>) -> gtk::MenuButton {
    let botonctcp = gtk::MenuButton::new();
    if ctcp_conn_name.len() > 11 {
        let aux = &ctcp_conn_name.as_str()[..9];
        let a = format! {"{}..", aux};
        botonctcp.set_label(a.as_str());
        botonctcp.set_tooltip_text(Some(ctcp_conn_name.clone().as_str()));
    } else {
        botonctcp.set_label(ctcp_conn_name.as_str());
    }

    let menu = Menu::new();
    let message = MenuItem::with_label("Message");
    let close = MenuItem::with_label("Close");

    let aux = ctcp_conn_name.clone();
    let pipe_aux2 = pipe.clone();
    message.connect_activate(move |_| {
        pipe_aux2
            .send(Event::MessageCTCPButtonClicked(aux.clone()))
            .unwrap();
    });

    let aux = ctcp_conn_name;
    let pipe_aux2 = pipe;
    close.connect_activate(move |_| {
        pipe_aux2
            .send(Event::UiCloseCTCPButtonClicked(aux.clone()))
            .unwrap();
    });

    message.show();
    close.show();
    menu.show();
    menu.append(&message);
    menu.append(&close);
    botonctcp.set_popup(Some(&menu));
    botonctcp.show();
    botonctcp
}

fn create_channel_list(parent_window: &gtk::ApplicationWindow, channels: &Vec<String>) {
    let w = MessageDialog::new(
        Some(parent_window),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Info,
        ButtonsType::None,
        "Canales",
    );
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    let listbox = gtk::ListBox::new();
    listbox.set_selection_mode(SelectionMode::None);
    for channel in channels {
        let lb = Label::new(Some(channel));
        lb.show();
        listbox.add(&lb);
    }
    listbox.show();
    vbox.add(&listbox);
    vbox.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }
    w.show_all();
}

fn create_ctcp_popup(parent_window: &gtk::ApplicationWindow, pipe_aux: Sender<Event>) {
    let w = MessageDialog::new(
        Some(parent_window),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Info,
        ButtonsType::None,
        "CTCP Message",
    );
    let vbox_main = gtk::Box::new(Orientation::Vertical, 0);
    vbox_main.set_halign(gtk::Align::Center);

    //Nickname
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    vbox.set_margin(10);
    vbox.set_halign(gtk::Align::End);
    let label = Label::new(Some("Usuario destino: "));
    vbox.add(&label);
    let uentry = Entry::new();
    vbox.add(&uentry);

    //IP
    let vbox2 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox2.set_halign(gtk::Align::End);
    vbox2.set_margin(10);
    let label2 = Label::new(Some("IP: "));
    vbox2.add(&label2);
    let uentry2 = Entry::new();
    vbox2.add(&uentry2);

    //Port
    let vbox3 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox3.set_halign(gtk::Align::End);
    vbox3.set_margin(10);
    let label3 = Label::new(Some("Puerto: "));
    vbox3.add(&label3);
    let uentry3 = Entry::new();
    vbox3.add(&uentry3);

    //Button
    let button = Button::new();
    button.set_label("Enviar");

    vbox_main.add(&vbox);
    vbox_main.add(&vbox2);
    vbox_main.add(&vbox3);
    vbox_main.add(&button);

    let w_clone = w.clone();
    button.connect_clicked(move |_| {
        if uentry.text().len() != 0 && uentry2.text().len() != 0 && uentry3.text().len() != 0 {
            pipe_aux
                .send(Event::UiStartCTCPWith(
                    uentry.text().to_string(),
                    uentry2.text().to_string(),
                    uentry3.text().to_string(),
                ))
                .unwrap();
            w_clone.close();
        }
    });

    vbox_main.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox_main);
    }
    w.show_all();
}

fn create_download_progress_popup(
    parent_window_and_pipe: (&gtk::ApplicationWindow, Sender<Event>),
    user: String,
    filesize: String,
    offset: String,
    filename: String,
    address: String,
    msg: String,
) -> ProgressDialogInfo {
    let w = MessageDialog::new(
        Some(parent_window_and_pipe.0),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Info,
        ButtonsType::None,
        "CTCP Message",
    );
    let vbox_main = gtk::Box::new(Orientation::Vertical, 0);
    vbox_main.set_halign(gtk::Align::Center);
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    vbox.set_margin(10);
    vbox.set_halign(gtk::Align::End);
    let text = format!("{} usuario {}:{}", msg, user, filename);
    let label = Label::new(Some(&text));
    vbox.add(&label);

    let vbox2 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox2.set_margin(10);
    vbox2.set_halign(gtk::Align::End);
    let progress_bar = gtk::ProgressBar::new();
    let offset_aux = f64::from(offset.parse::<i32>().unwrap());
    let filesize_aux = f64::from(filesize.parse::<i32>().unwrap());
    let progress_actual = offset_aux / filesize_aux;
    progress_bar.set_fraction(progress_actual);
    vbox2.add(&progress_bar);
    vbox_main.add(&vbox);
    vbox_main.add(&vbox2);
    vbox_main.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox_main);
    }
    w.connect_destroy(move |_| {
        parent_window_and_pipe
            .1
            .send(Event::UiCloseProgressWindow(user.clone(), address.clone()))
            .unwrap();
    });
    w.show_all();
    ProgressDialogInfo {
        window: w,
        is_closed: false,
        progress_bar,
        filesize: filesize_aux,
        filename,
    }
}

fn create_dcc_send_popup(parent_window: &gtk::ApplicationWindow, pipe_aux: Sender<Event>) {
    let w = MessageDialog::new(
        Some(parent_window),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Info,
        ButtonsType::None,
        "CTCP Message",
    );
    let vbox_main = gtk::Box::new(Orientation::Vertical, 0);
    vbox_main.set_halign(gtk::Align::Center);

    //Nickname
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    vbox.set_margin(10);
    vbox.set_halign(gtk::Align::End);
    let label = Label::new(Some("Usuario destino: "));
    vbox.add(&label);
    let uentry = Entry::new();
    vbox.add(&uentry);

    //IP
    let vbox2 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox2.set_halign(gtk::Align::End);
    vbox2.set_margin(10);
    let label2 = Label::new(Some("IP: "));
    vbox2.add(&label2);
    let uentry2 = Entry::new();
    vbox2.add(&uentry2);

    //Port
    let vbox3 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox3.set_halign(gtk::Align::End);
    vbox3.set_margin(10);
    let label3 = Label::new(Some("Puerto: "));
    vbox3.add(&label3);
    let uentry3 = Entry::new();
    vbox3.add(&uentry3);

    //File Name
    let vbox4 = gtk::Box::new(Orientation::Horizontal, 0);
    vbox4.set_halign(gtk::Align::End);
    vbox4.set_margin(10);
    let label4 = Label::new(Some("Archivo: "));
    vbox4.add(&label4);
    let uentry4 = Entry::new();
    uentry4.set_editable(false);
    let open_button = gtk::Button::new();
    open_button.set_label("File");
    let filename_entry = uentry4.clone();
    open_button.connect_clicked(clone!(@weak w => move |_| {
        let file_chooser = gtk::FileChooserDialog::new(
            Some("Open File"),
            Some(&w),
            gtk::FileChooserAction::Open,
        );
        file_chooser.set_widget_name("filechooser");
        file_chooser.add_buttons(&[
            ("Open", gtk::ResponseType::Ok),
            ("Cancel", gtk::ResponseType::Cancel),
        ]);
        file_chooser.connect_response(clone!(@weak filename_entry => move |file_chooser, response| {
            if response == gtk::ResponseType::Ok {
                let filename = file_chooser.filename().expect("Couldn't get filename");
                filename_entry.set_text(filename.to_str().unwrap());

            }
            file_chooser.close();
        }));

        file_chooser.show_all();
    }));

    vbox4.add(&uentry4);
    vbox4.add(&open_button);

    let vbox5 = gtk::Box::new(Orientation::Horizontal, 0);
    let label5 = Label::new(Some("Comprimir: "));
    let checkbutton1 = gtk::CheckButton::new();
    vbox5.add(&label5);
    vbox5.add(&checkbutton1);
    vbox5.set_halign(gtk::Align::End);
    vbox5.set_margin_end(10);
    vbox5.set_margin_bottom(10);
    //Button
    let button = Button::new();
    button.set_label("Enviar");

    vbox_main.add(&vbox);
    vbox_main.add(&vbox2);
    vbox_main.add(&vbox3);
    vbox_main.add(&vbox4);
    vbox_main.add(&vbox5);
    vbox_main.add(&button);

    let w_clone = w.clone();
    button.connect_clicked(move |_| {
        if uentry.text().len() != 0 && uentry2.text().len() != 0 && uentry3.text().len() != 0 {
            pipe_aux
                .send(Event::UiStartDCCSendWith(
                    uentry.text().to_string(),
                    uentry2.text().to_string(),
                    uentry3.text().to_string(),
                    uentry4.text().to_string(),
                    checkbutton1.is_active(),
                ))
                .unwrap();
            w_clone.close();
        }
    });

    vbox_main.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox_main);
    }
    w.show_all();
}

fn create_popup(parent_window: &gtk::ApplicationWindow, message: &String) {
    let w = MessageDialog::new(
        Some(parent_window),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Info,
        ButtonsType::None,
        "Finalizó",
    );
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    let label = gtk::Label::new(Some(message));
    vbox.add(&label);
    vbox.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }
    w.show_all();
}

fn create_error_message(parent_window: &gtk::ApplicationWindow, error: &String) {
    let w = MessageDialog::new(
        Some(parent_window),
        DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Error,
        ButtonsType::None,
        "Error",
    );
    let vbox = gtk::Box::new(Orientation::Horizontal, 0);
    let label = gtk::Label::new(Some(error));
    vbox.add(&label);
    vbox.show();
    for widget in w.children() {
        let p = widget.downcast::<gtk::Box>().unwrap();
        p.add(&vbox);
    }
    w.show_all();
}

fn parse_client_message(message: String) -> Vec<String> {
    let indice_desc = message.find(' ');
    match indice_desc {
        Some(indice) => {
            let desc = &message.as_str()[indice + 1..];
            let code = &message.as_str()[..indice];
            let respuesta = vec![code.to_string(), desc.to_string()];
            respuesta
        }
        None => {
            vec![message]
        }
    }
}
