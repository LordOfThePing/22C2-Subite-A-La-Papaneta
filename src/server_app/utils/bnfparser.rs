//! parser for IRC commands in BNF format
use crate::command_result::{self as cr, CommandResult};
use crate::server_app::channel::is_channel;
use crate::server_app::command::away::Away;
use crate::server_app::command::server::ServerMSG;
use crate::server_app::command::*;
use crate::server_app::command::squit::SQuit;
use join::Join;
use list::List;
use names::Names;
use nick::Nick;
use kick::Kick; 
use notice::Notice;
use oper::Oper;
use mode::UserMode;
use mode::ChannelMode;
use part::Part;
use pass::Pass;
use privmsg::PrivMsg;
use topic::Topic;
use quit::Quit;
use user::User;
use who::Who;
use whois::WhoIs;
use invite::Invite;

use super::tokenizer;

/// Receives a String and tries to parse it as an IRC command
///
/// If its a valid command, the corresponding Command structure is returned, wrapped by Ok()
///
/// If not, an error indicating what makes it invalid is returned, wrapped by Err()
pub fn parse(line: String) -> Result<Command, CommandResult> {
    let mut tokens = tokenizer(line, ' ');

    if tokens.is_empty() {
        return Err(cr::err_unknowncommand());
    }

    let prefix = parse_prefix(&mut tokens);
    let cmd = parse_aux(tokens, prefix)?;

    Ok(Command {
        executable: cmd,
        connection_id: None,
    })
}

fn parse_aux(
    tokens: Vec<String>,
    prefix: Option<String>,
) -> Result<Box<dyn CommandType>, CommandResult> {
    let num_of_tokens = tokens.len();

    match tokens[0].as_str() {
        "PASS" => {
            if num_of_tokens >= 2 {
                Ok(Box::new(Pass {
                    password: tokens[1].clone(),
                }))
            } else {
                Err(cr::err_needmoreparams("PASS".to_string()))
            }
        }

        "NICK" => {
            if num_of_tokens >= 3 {
                Ok(Box::new(Nick {
                    prefix,
                    nickname: tokens[1].clone(),
                    hopcount: Some(tokens[2].parse::<u8>().unwrap()),
                }))
            } else if num_of_tokens == 2 {
                Ok(Box::new(Nick {
                    prefix,
                    nickname: tokens[1].clone(),
                    hopcount: None,
                }))
            } else {
                Err(cr::err_nonicknamegiven())
            }
        }

        "USER" => {
            if num_of_tokens >= 5 {
                let realname = parse_real_name(&tokens, 4);
                Ok(Box::new(User {
                    prefix,
                    username: tokens[1].clone(),
                    hostname: tokens[2].clone(),
                    servername: tokens[3].clone(),
                    realname,
                }))
            } else {
                Err(cr::err_needmoreparams("USER".to_string()))
            }
        }

        "OPER" => {
            if num_of_tokens >= 3 {
                Ok(Box::new(Oper {
                    prefix, 
                    nickname: tokens[1].clone(),
                    password: tokens[2].clone(),
                }))
            } else {
                Err(cr::err_needmoreparams("OPER".to_string()))
            }
        }

        "QUIT" => {
            if num_of_tokens >= 2 {
                Ok(Box::new(Quit {
                    prefix,
                    quit_message: Some(parse_real_name(&tokens, 1)),
                }))
            } else {
                Ok(Box::new(Quit {
                    prefix, 
                    quit_message: None }))
            }
        }
        "SQUIT" => {
            match num_of_tokens{
                1 => {
                    Ok(Box::new(SQuit{
                        prefix,
                        quitting_server: tokens[1].clone(),
                        comment: None,
                    }))
                },
                _ => {
                    Ok(Box::new(SQuit{
                        prefix,
                        quitting_server: tokens[1].clone(),
                        comment: Some(parse_real_name(&tokens, 2)),
                    }))
                },
            }
        }

        "PRIVMSG" => {
            if num_of_tokens >= 3 {
                Ok(Box::new(PrivMsg {
                    prefix, 
                    receivers: parse_receivers(tokens[1].clone()),
                    message: parse_real_name(&tokens, 2),
                }))
            } else {
                Err(cr::err_needmoreparams("PRIVMSG".to_string()))
            }
        }

        "JOIN" => {
            if num_of_tokens >= 2 {
                let keys = match num_of_tokens {
                    2 => Vec::new(),
                    _ => parse_keys(tokens[2].clone()),
                };
                match parse_channels(tokens[1].clone()) {
                    Ok(channels) => Ok(Box::new(Join { prefix, channels, keys })),
                    Err(_e) => Err(cr::err_nosuchchannel(tokens[1].clone())),
                }
            } else {
                Err(cr::err_needmoreparams("JOIN".to_string()))
            }
        }

        "PART" => {
            if num_of_tokens >= 2 {
                match parse_channels(tokens[1].clone()) {
                    Ok(channels) => Ok(Box::new(Part { prefix, channels })),
                    Err(_) => Err(cr::err_nosuchchannel(tokens[1].clone())),
                }
            } else {
                Err(cr::err_needmoreparams("PART".to_string()))
            }
        }

        "NAMES" => {
            if num_of_tokens < 2 {
                Ok(Box::new(Names { channels: None }))
            } else {
                match parse_channels(tokens[1].clone()) {
                    Ok(ch) => Ok(Box::new(Names { channels: Some(ch) })),
                    Err(_e) => Err(cr::err_nosuchchannel(tokens[1].clone())),
                }
            }
        }

        "LIST" => {
            if num_of_tokens < 2 {
                Ok(Box::new(List { channels: None }))
            } else {
                match parse_channels(tokens[1].clone()) {
                    Ok(ch) => Ok(Box::new(List { channels: Some(ch) })),
                    Err(_e) => Err(cr::err_nosuchchannel(tokens[1].clone())),
                }
            }
        }

        "NOTICE" => {
            if num_of_tokens >= 3 {
                Ok(Box::new(Notice {
                    receivers: parse_receivers(tokens[1].clone()),
                    message: parse_real_name(&tokens, 2),
                }))
            } else {
                Err(cr::err_needmoreparams("NOTICE".to_string()))
            }
        }
        "WHO" => {
            if num_of_tokens == 2 {
                Ok(Box::new(Who {
                    query: Some(tokens[1].clone()),
                    oper: false,
                }))
            } else if num_of_tokens >= 3 {
                Ok(Box::new(Who {
                    query: Some(tokens[1].clone()),
                    oper: tokens[2] == "o",
                }))
            } else {
                Ok(Box::new(Who {
                    query: None,
                    oper: false,
                }))
            }
        }

        "WHOIS" => {
            if num_of_tokens == 2 {
                Ok(Box::new(WhoIs {
                    nickmask: tokenizer(tokens[1].clone(), ','),
                    server: None,
                }))
            } else if num_of_tokens >= 3 {
                Ok(Box::new(WhoIs {
                    nickmask: tokenizer(tokens[2].clone(), ','),
                    server: Some(tokens[1].clone()),
                }))
            } else {
                Err(cr::err_needmoreparams("WHOIS".to_string()))
            }
        }
        "TOPIC" => {
            if num_of_tokens == 2 {
                Ok(Box::new(Topic {
                    prefix,
                    channel: tokens[1].clone(),
                    topic: None,
                }))
            } else if num_of_tokens >= 3 {
                Ok(Box::new(Topic {
                    prefix,
                    channel: tokens[1].clone(),
                    topic: Some(parse_real_name(&tokens, 2)),
                }))
            } else {
                Err(cr::err_needmoreparams("TOPIC".to_string()))
            }
        }

        "KICK" => {
            if num_of_tokens == 3 {
                Ok(Box::new(Kick {
                    prefix, 
                    channel_names: tokenizer(tokens[1].clone(), ','),
                    nicknames: tokenizer(tokens[2].clone(), ','),
                    comment: None,
                }))
            } else if num_of_tokens >= 4 {
                Ok(Box::new(Kick {
                    prefix, 
                    channel_names: tokenizer(tokens[1].clone(), ','),
                    nicknames: tokenizer(tokens[2].clone(), ','),
                    comment: Some(parse_real_name(&tokens, 3)),
                }))
            } else {
                Err(cr::err_needmoreparams("KICK".to_string()))
            }
        }

        "AWAY" => {
            if num_of_tokens >= 2 {
                Ok(Box::new(Away {
                    prefix, 
                    message: parse_real_name(&tokens, 1),
                }))
            } else {
                Ok(Box::new(Away {
                    prefix, 
                    message: String::from(""),
                }))
            }
        }
        "SERVER" => {
            if num_of_tokens >= 2 {
                Ok(Box::new(ServerMSG {
                    prefix, 
                    servername: tokens[1].to_string(),
                }))
            } else {
                Err(cr::err_needmoreparams("SERVER".to_string()))
            }
        }

        "MODE" => {
            if num_of_tokens < 3 {
                return Err(cr::err_needmoreparams("MODE".to_string()));
            }
            //INVALID SYNTAX
            if !tokens[2].starts_with('+') && !tokens[2].starts_with('-') {
                return Err(cr::err_unknowncommand());
            } 
            
            let name = tokens[1].clone();
            let (operation,flags): (char, String) = (
                tokens[2].chars().next().unwrap(),
                tokens[2].chars().skip(1).collect());
                
            let arg = match tokens.len(){
                3 => None,
                _ => Some(tokens[3].clone()),
            };
            
            //println!("{} {} {:?}", name.starts_with('#'), String::from("opsitnmlbvk").contains(&flag), flag);
            
            //CHANNEL MODE
            if name.starts_with('#') || name.starts_with('&'){
                Ok(Box::new(ChannelMode{
                    prefix, 
                    channel_name: name,
                    operation,
                    flags,
                    arg,
                }))
            
            //USER MODE
            } else {
                Ok(Box::new(UserMode{
                    prefix, 
                    nickname: name,
                    operation,
                    flags,
                })) 

            }
        }

        "INVITE" => {
            if num_of_tokens >= 3 {
                Ok(Box::new(Invite {
                    prefix,
                    nickname: tokens[1].clone(),
                    channel: tokens[2].clone()
                }))
            } else {
                Err(cr::err_needmoreparams("INVITE".to_string()))
            }
        }

        _ => Err(cr::err_unknowncommand()),
    }
}

fn parse_prefix(tokens: &mut Vec<String>) -> Option<String> {
    if tokens[0].starts_with(':') {
        Some(tokens.remove(0)[1..].to_string())
    } else {
        None
    }
}

fn parse_receivers(receivers: String) -> Vec<String> {
    tokenizer(receivers, ',')
}

fn parse_channels(channels: String) -> Result<Vec<String>, String> {
    let channels = tokenizer(channels, ',');
    for channel_name in &channels {
        if !is_channel(channel_name.clone()) {
            return Err("All Channel names must begin with either '&' or '#'\n".to_string());
        }
    }
    Ok(channels)
}

fn parse_keys(keys: String) -> Vec<String> {
    tokenizer(keys, ',')
}

fn parse_real_name(tokens: &[String], start_from: usize) -> String {
    let mut real_name: String;
    if tokens[start_from].starts_with(':') {
        real_name = tokens[start_from][1..].to_string();
        for token in tokens.iter().skip(start_from + 1) {
            real_name += " ";
            real_name += token;
        }
    } else {
        real_name = tokens[start_from].clone();
    }
    real_name
}

#[test]
fn parse_prefix_sin_prefijo_devuelve_none() {
    let mut tokens = Vec::new();
    tokens.push(String::from("PASS"));
    tokens.push(String::from("p4ssw0rd"));
    assert_eq!(None, parse_prefix(&mut tokens));
}

#[test]
fn parse_prefix_sin_prefijo_devuelve_some() {
    let mut tokens = Vec::new();
    tokens.push(String::from(":Wiz"));
    tokens.push(String::from("Nick"));
    tokens.push(String::from("Khalifa"));

    assert_eq!("Wiz", parse_prefix(&mut tokens).unwrap());
}

#[test]
fn parse_correcto_de_pass() {
    let line = String::from("PASS p4ssw0rd");
    let comm = parse(line).unwrap();
    let comm_p: &Pass = (*comm.executable).as_any().downcast_ref::<Pass>().unwrap();
    assert_eq!(
        Pass {
            password: "p4ssw0rd".to_string(),
        },
        *comm_p
    )
}

#[test]
fn parse_correcto_de_nick_sin_prefijo_ni_hopcount() {
    let line = String::from("NICK john");
    let comm = parse(line).unwrap();
    let comm_n: &Nick = (*comm.executable).as_any().downcast_ref::<Nick>().unwrap();

    assert_eq!(
        Nick {
            prefix: None,
            nickname: "john".to_string(),
            hopcount: None,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_privmsg() {
    let line = String::from("PRIVMSG Pedro :un mensaje cualquiera");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &PrivMsg = (*comm.executable).as_any().downcast_ref::<PrivMsg>().unwrap();

    assert_eq!(
        PrivMsg {
            prefix: None,
            receivers: vec!["Pedro".to_string()],
            message: "un mensaje cualquiera".to_string(),
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_join() {
    let line = String::from("JOIN &canalpepe");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Join = (*comm.executable).as_any().downcast_ref::<Join>().unwrap();

    assert_eq!(
        Join {
            prefix: None,
            channels: vec!["&canalpepe".to_string()],
            keys: Vec::new(),
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_join_con_keys() {
    let line = String::from("JOIN &canalotro clave1");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Join = (*comm.executable).as_any().downcast_ref::<Join>().unwrap();

    assert_eq!(
        Join {
            prefix: None,
            channels: vec!["&canalotro".to_string()],
            keys: vec!["clave1".to_string()],
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_part() {
    let line = String::from("PART &canalequis");
    let comm = parse(line.clone()).unwrap();
    let comm_part: &Part = (*comm.executable).as_any().downcast_ref::<Part>().unwrap();

    assert_eq!(
        Part {
            prefix: None,
            channels: vec!["&canalequis".to_string()],
        },
        *comm_part
    );
}
#[test]
fn comando_part_vacio_error() {
    let line = String::from("PART");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn parse_correcto_de_notice() {
    let line = String::from("NOTICE Receptor :mensaje testeando");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Notice = (*comm.executable).as_any().downcast_ref::<Notice>().unwrap();

    assert_eq!(
        Notice {
            receivers: vec!["Receptor".to_string()],
            message: "mensaje testeando".to_string(),
        },
        *comm_n
    );
}
#[test]
fn comando_notice_falta_mensaje_error() {
    let line = String::from("NOTICE receptor");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams("NOTICE".to_string()),
        comm
    );
}
#[test]
fn parse_correcto_de_list() {
    let line = String::from("LIST &canalequis,#otrocanal");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &List = (*comm.executable).as_any().downcast_ref::<List>().unwrap();

    assert_eq!(
        List {
            channels: Some(vec!["&canalequis".to_string(), "#otrocanal".to_string()]),
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_list_vacio() {
    let line = String::from("LIST");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &List = (*comm.executable).as_any().downcast_ref::<List>().unwrap();

    assert_eq!(
        List {
            channels: None, 
        },
        *comm_n
    );
}
#[test]
fn comando_part_malcanal_error() {
    let line = String::from("PART canaleqismalescrito");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_nosuchchannel("canaleqismalescrito".to_string()),
        comm
    );
}
#[test]
fn comando_list_malcanal_error() {
    let line = String::from("LIST otrocanalmalo");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_nosuchchannel("otrocanalmalo".to_string()),
        comm
    );
}
#[test]
fn comando_names_malcanal_error() {
    let line = String::from("NAMES malasooo");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_nosuchchannel("malasooo".to_string()),
        comm
    );
}
#[test]
fn parse_correcto_de_names() {
    let line = String::from("NAMES &canalequis");
    let comm = parse(line.clone()).unwrap();
    let comm_names: &Names = (*comm.executable).as_any().downcast_ref::<Names>().unwrap();

    assert_eq!(
        Names {
            channels: Some(vec!["&canalequis".to_string()]),
        },
        *comm_names
    );
}
#[test]
fn parse_correcto_de_names_vacio() {
    let line = String::from("NAMES");
    let comm = parse(line.clone()).unwrap();
    let comm_names: &Names = (*comm.executable).as_any().downcast_ref::<Names>().unwrap();

    assert_eq!(
        Names {
            channels: None,
        },
        *comm_names
    );
}
#[test]
fn parse_correcto_de_who_dos_args() {
    let line = String::from("WHO querycualquiera");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Who = (*comm.executable).as_any().downcast_ref::<Who>().unwrap();

    assert_eq!(
        Who {
            query: Some("querycualquiera".to_string()),
            oper: false,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_who_tres_args() {
    let line = String::from("WHO querycualquiera o");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Who = (*comm.executable).as_any().downcast_ref::<Who>().unwrap();

    assert_eq!(
        Who {
            query: Some("querycualquiera".to_string()),
            oper: true,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_who_vacio() {
    let line = String::from("WHO");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Who = (*comm.executable).as_any().downcast_ref::<Who>().unwrap();

    assert_eq!(
        Who {
            query: None,
            oper: false,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_whois_dos_args() {
    let line = String::from("WHOIS segundoarg");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &WhoIs = (*comm.executable).as_any().downcast_ref::<WhoIs>().unwrap();

    assert_eq!(
        WhoIs {
            nickmask: vec!["segundoarg".to_string()],
            server: None,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_whois_tres_args() {
    let line = String::from("WHOIS servidor segundoarg,otroarg ");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &WhoIs = (*comm.executable).as_any().downcast_ref::<WhoIs>().unwrap();

    assert_eq!(
        WhoIs {
            nickmask: vec!["segundoarg".to_string(), "otroarg".to_string()],
            server: Some("servidor".to_string()),
        },
        *comm_n
    );
}
#[test]
fn comando_whois_faltanparams_error() {
    let line = String::from("WHOIS");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn parse_correcto_de_topic_dos_args() {
    let line = String::from("TOPIC segundoarg");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Topic = (*comm.executable).as_any().downcast_ref::<Topic>().unwrap();

    assert_eq!(
        Topic {
            prefix: None,
            channel: "segundoarg".to_string(),
            topic: None,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_topic_tres_args() {
    let line = String::from("TOPIC segundoarg :tercerarg es un topic");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Topic = (*comm.executable).as_any().downcast_ref::<Topic>().unwrap();

    assert_eq!(
        Topic {
            prefix: None,
            channel: "segundoarg".to_string(),
            topic: Some("tercerarg es un topic".to_string()),
        },
        *comm_n
    );
}
#[test]
fn comando_topic_faltanparams_error() {
    let line = String::from("TOPIC");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn parse_correcto_de_kick() {
    let line = String::from("KICK segundo,otro tercero,mastodavia");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Kick = (*comm.executable).as_any().downcast_ref::<Kick>().unwrap();

    assert_eq!(
        Kick {
            prefix: None,
            channel_names: vec!["segundo".to_string(), "otro".to_string()],
            nicknames: vec!["tercero".to_string(), "mastodavia".to_string()],
            comment: None,
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_kick_con_mensaje() {
    let line = String::from("KICK segundo,otro tercero,mastodavia :le agrego mensaje de KICK ");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Kick = (*comm.executable).as_any().downcast_ref::<Kick>().unwrap();

    assert_eq!(
        Kick {
            prefix: None,
            channel_names: vec!["segundo".to_string(), "otro".to_string()],
            nicknames: vec!["tercero".to_string(), "mastodavia".to_string()],
            comment: Some("le agrego mensaje de KICK".to_string()),
        },
        *comm_n
    );
}
#[test]
fn comando_kick_faltanparams_error() {
    let line = String::from("KICK unparam");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams("KICK".to_string()),
        comm
    );
}

#[test]
fn parse_correcto_de_away_con_mensaje() {
    let line = String::from("AWAY :mensaje de away");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Away = (*comm.executable).as_any().downcast_ref::<Away>().unwrap();

    assert_eq!(
        Away {
            prefix: None,
            message: "mensaje de away".to_string() 
        },
        *comm_n
    );
}
#[test]
fn parse_correcto_de_away_sin_args() {
    let line = String::from("AWAY");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Away = (*comm.executable).as_any().downcast_ref::<Away>().unwrap();

    assert_eq!(
        Away {
            prefix: None,
            message: String::from("")
        },
        *comm_n
    );
}

#[test]
fn parse_correcto_de_server() {
    let line = String::from("SERVER nombreserver");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &ServerMSG = (*comm.executable).as_any().downcast_ref::<ServerMSG>().unwrap();

    assert_eq!(
        ServerMSG {
            prefix: None,
            servername: "nombreserver".to_string(), 
        },
        *comm_n
    );
}
#[test]
fn comando_server_faltanparams_error() {
    let line = String::from("SERVER");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}

#[test]
fn parse_correcto_de_invite() {
    let line = String::from("INVITE nickname channel");
    let comm = parse(line.clone()).unwrap();
    let comm_n: &Invite = (*comm.executable).as_any().downcast_ref::<Invite>().unwrap();

    assert_eq!(
        Invite {
            prefix: None,
            nickname: "nickname".to_string(), 
            channel: "channel".to_string(), 
        },
        *comm_n
    );
}
#[test]
fn comando_invite_faltanparams_error() {
    let line = String::from("INVITE uno");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams("INVITE".to_string()),
        comm
    );
}
#[test]
fn comando_error() {
    let line = String::from("Hola jejeje");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_unknowncommand(),
        comm
    );
}
#[test]
fn comando_mode_faltanparams_error() {
    let line = String::from("MODE");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}


#[test]
fn comando_mode_unk_command_error() {
    let line = String::from("MODE canalsarpao %o");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_unknowncommand(),
        comm
    );
}


#[test]
fn parse_correcto_de_nick_con_prefijo_y_hopcount() {
    let line = String::from(":john-wick NICK john 2");
    let comm = parse(line).unwrap();
    let comm_nick: &Nick = (*comm.executable).as_any().downcast_ref::<Nick>().unwrap();

    assert_eq!(
        Nick {
            prefix: Some("john-wick".to_string()),
            nickname: "john".to_string(),
            hopcount: Some(2_u8),
        },
        *comm_nick
    );
}

#[test]
fn parse_correcto_de_user() {
    let line = String::from(":u2 USER username hostname servername realname");
    let comm = parse(line).unwrap();
    let comm_user: &User = (*comm.executable).as_any().downcast_ref::<User>().unwrap();

    assert_eq!(
        User {
            prefix: Some("u2".to_string()),
            username: "username".to_string(),
            hostname: "hostname".to_string(),
            servername: "servername".to_string(),
            realname: "realname".to_string()
        },
        *comm_user
    );
}

#[test]
fn parse_correcto_de_user_con_realname_con_espacios() {
    let line = String::from(":u2 USER username hostname servername :real name is juan");
    let comm = parse(line).unwrap();
    let comm_user: &User = (*comm.executable).as_any().downcast_ref::<User>().unwrap();

    assert_eq!(
        User {
            prefix: Some("u2".to_string()),
            username: "username".to_string(),
            hostname: "hostname".to_string(),
            servername: "servername".to_string(),
            realname: "real name is juan".to_string()
        },
        *comm_user
    );
}

#[test]
fn parse_correcto_de_oper() {
    let line = String::from("OPER user password");
    let comm = parse(line).unwrap();
    let comm_oper: &Oper = (*comm.executable).as_any().downcast_ref::<Oper>().unwrap();

    assert_eq!(
        Oper {
            prefix: None, 
            nickname: "user".to_string(),
            password: "password".to_string()
        },
        *comm_oper
    );
}

#[test]
fn parse_correcto_de_quit() {
    let line = String::from("QUIT exit");
    let comm = parse(line).unwrap();
    let comm_quit: &Quit = (*comm.executable).as_any().downcast_ref::<Quit>().unwrap();

    assert_eq!(
        Quit {
            prefix: None, 
            quit_message: Some("exit".to_string())
        },
        *comm_quit
    );
}

#[test]
fn parse_correcto_de_channelmode_secret() {
    let line = String::from("MODE #betobeto +s");
    let comm = parse(line).unwrap();
    let comm_mode: &ChannelMode = (*comm.executable).as_any().downcast_ref::<ChannelMode>().unwrap();

    assert_eq!(
        ChannelMode{
            prefix: None,
            channel_name: "#betobeto".to_string(),
            operation: '+',
            flags: "s".to_string(),
            arg: None,
        },
        *comm_mode
    );
}
#[test]
fn parse_correcto_de_channelmode_invite_only() {
    let line = String::from("MODE &betobeto +i");
    let comm = parse(line).unwrap();
    let comm_mode: &ChannelMode = (*comm.executable).as_any().downcast_ref::<ChannelMode>().unwrap();

    assert_eq!(
        ChannelMode{
            prefix: None,
            channel_name: "&betobeto".to_string(),
            operation: '+',
            flags: "i".to_string(),
            arg: None,
        },
        *comm_mode
    );
}

#[test]
fn parse_correcto_de_usermodemode_invisible() {
    let line = String::from("MODE Pedro +i");
    let comm = parse(line).unwrap();
    let comm_mode: &UserMode = (*comm.executable).as_any().downcast_ref::<UserMode>().unwrap();

    assert_eq!(
        UserMode{
            prefix: None,
            nickname: "Pedro".to_string(),
            operation: '+',
            flags: "i".to_string(),
        },
        *comm_mode
    );
}

#[test]
fn parse_correcto_de_channelmode_set_ops() {
    let line = String::from("MODE #cuadr +o usuarioequis");
    let comm = parse(line).unwrap();
    let comm_mode: &ChannelMode = (*comm.executable).as_any().downcast_ref::<ChannelMode>().unwrap();

    assert_eq!(
        ChannelMode{
            prefix: None,
            channel_name: "#cuadr".to_string(),
            operation: '+',
            flags: "o".to_string(),
            arg: Some("usuarioequis".to_string()),
        },
        *comm_mode
    );
}


#[test]
fn comando_quit_vacio() {
    let line = String::from("QUIT");
    let comm = parse(line.clone()).unwrap();
    let comm_pass: &Quit = (*comm.executable).as_any().downcast_ref::<Quit>().unwrap();
    assert_eq!(
        Quit {
            prefix: None, 
            quit_message: None
        },
        *comm_pass
    );
}
#[test]
fn un_comando_que_no_lleva_prefijos_lo_ignora_si_hay_alguno() {
    let line = String::from(":pref PASS password");
    let comm = parse(line).unwrap();
    let comm_pass: &Pass = (*comm.executable).as_any().downcast_ref::<Pass>().unwrap();

    assert_eq!(
        Pass {
            password: "password".to_string()
        },
        *comm_pass
    );
}
#[test]
fn mando_linea_vacia() {
    let line = String::new();
    let comm = parse(line).unwrap_err();
    assert_eq!(
        cr::err_unknowncommand(),
        comm
    );
}
#[test]
fn comando_nick_vacio() {
    let line = String::from("NICK");
    let comm = parse(line).unwrap_err();
    assert_eq!(
        cr::err_nonicknamegiven(),
        comm
    );
}
#[test]
fn comando_user_vacio() {
    let line = String::from("USER");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}

#[test]
fn comando_pass_vacio() {
    let line = String::from("PASS");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn comando_oper_vacio() {
    let line = String::from("OPER");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn comando_privmsg_vacio() {
    let line = String::from("PRIVMSG Pedro");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams("PRIVMSG".to_string()),
        comm
    );
}
#[test]
fn comando_join_vacio() {
    let line = String::from("JOIN");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_needmoreparams(line),
        comm
    );
}
#[test]
fn comando_join_error() {
    let line = String::from("JOIN canalmalescrito");
    let comm = parse(line.clone()).unwrap_err();
    assert_eq!(
        cr::err_nosuchchannel("canalmalescrito".to_string()),
        comm
    );
}

// #[test]
// fn un_comando_que_con_insuficientes_params_devuelve_nothing() {
//     let line = String::from("USER user");
//     let comm = parse(line);
//     let comm_nocmd: &NoCMD = (*comm.executable).as_any().downcast_ref::<NoCMD>().unwrap();

//     assert_eq!(
//         NoCMD {
//             error_code: Some("err_needmoreparams".to_string())
//         },
//         *comm_nocmd
//     );
// }

// #[test]
// fn un_comando_desconocido_devuelve_nothing() {
//     let line = String::from("UNKNOWN arg1");
//     let comm = parse(line);
//     let comm_nocmd: &NoCMD = (*comm.executable).as_any().downcast_ref::<NoCMD>().unwrap();

//     assert_eq!(
//         NoCMD {
//             error_code: Some("ERR_UNKNOWNCMD".to_string())
//         },
//         *comm_nocmd
//     );
// }
