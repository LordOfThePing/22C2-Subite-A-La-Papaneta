
use crate::utils::tokenizer;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Pass(Pass),
    Nick(Nick),
    User(User),
    Oper(Oper),
    Quit(Quit),
    Nothing,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    password: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Nick {
    prefix: Option<String>,
    nickname: String,
    hopcount: Option<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    prefix: Option<String>,
    username: String,
    hostname: String,
    servername: String,
    realname: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Oper {
    user: String,
    password: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Quit {
    quit_message: Option<String>,
}

pub fn parse(line: String) -> Command {

    let mut tokens = tokenizer(line, ' ');

    if tokens.len() == 0 {
        return Command::Nothing;
    }

    let prefix = parse_prefix(&mut tokens);
    parse_aux(tokens, prefix)
}

fn parse_aux(tokens: Vec<String>, prefix: Option<String>) -> Command {
    let num_of_tokens = tokens.len();

    if num_of_tokens == 0 {
        return Command::Nothing;
    }

    match tokens[0].as_str() {
        "PASS" => {
            if num_of_tokens >= 2 {
                Command::Pass(Pass {
                    password: tokens[1].clone(),
                })
            } else {
                Command::Nothing
            }
        }

        "NICK" => {
            if num_of_tokens >= 3 {
                Command::Nick(Nick {
                    prefix,
                    nickname: tokens[1].clone(),
                    hopcount: Some(tokens[2].parse::<u8>().unwrap()),
                })
            } else if num_of_tokens == 2 {
                Command::Nick(Nick {
                    prefix,
                    nickname: tokens[1].clone(),
                    hopcount: None,
                })
            } else {
                Command::Nothing
            }
        }

        "USER" => {
            if num_of_tokens >= 5 {
                let realname = parse_real_name(&tokens);
                Command::User(User {
                    prefix,
                    username: tokens[1].clone(),
                    hostname: tokens[2].clone(),
                    servername: tokens[3].clone(),
                    realname,

                })
            } else {
                Command::Nothing
            }
        }

        "OPER" => {
            if num_of_tokens >= 2 {
                Command::Oper(Oper {
                    user: tokens[1].clone(),
                    password: tokens[2].clone(),
                })
            } else {
                Command::Nothing
            }
        }

        "QUIT" => {
            if num_of_tokens >= 2 {
                Command::Quit(Quit {
                    quit_message: Some(tokens[1].clone()),
                })
            } else {
                Command::Quit(Quit { quit_message: None })
            }
        }
        _ => Command::Nothing,
    }
}

fn parse_prefix(tokens: &mut Vec<String>) -> Option<String> {
    if tokens[0].chars().next().unwrap() == ':' {
        Some(tokens.remove(0)[1..].to_string())
    } else {
        None
    }
}

fn parse_real_name(tokens: &Vec<String>) -> String {
    let mut real_name: String;
    if tokens[4].chars().next().unwrap() == ':' {
        real_name = tokens[4][1..].to_string();
        for i in 5..tokens.len() {
            real_name += " ";
            real_name += &tokens[i];
        }
    } else {
        real_name = tokens[4].clone();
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

    assert_eq!(Some(String::from("Wiz")), parse_prefix(&mut tokens));
}

#[test]
fn parse_correcto_de_pass() {
    let line = String::from("PASS p4ssw0rd");
    let pass = Command::Pass(Pass {
        password: String::from("p4ssw0rd"),
    });
    assert_eq!(pass, parse(line));
}

#[test]
fn parse_correcto_de_nick_sin_prefijo_ni_hopcount() {
    let line = String::from("NICK john");
    let nick = Command::Nick(Nick {
        prefix: None,
        nickname: String::from("john"),
        hopcount: None,
    });

    assert_eq!(nick, parse(line));
}

#[test]
fn parse_correcto_de_nick_con_prefijo_y_hopcount() {
    let line = String::from(":john-wick NICK john 2");
    let nick = Command::Nick(Nick {
        prefix: Some(String::from("john-wick")),
        nickname: String::from("john"),
        hopcount: Some(2 as u8),
    });

    assert_eq!(nick, parse(line));
}

#[test]
fn parse_correcto_de_user() {
    let line = String::from(":u2 USER username hostname servername realname");
    let user = Command::User(User {
        prefix: Some(String::from("u2")),
        username: String::from("username"),
        hostname: String::from("hostname"),
        servername: String::from("servername"),
        realname: String::from("realname"),
    });

    assert_eq!(user, parse(line));
}

#[test]
fn parse_correcto_de_user_con_realname_con_espacios() {
    let line = String::from(":u2 USER username hostname servername :real name is juan");
    let user = Command::User(User {
        prefix: Some(String::from("u2")),
        username: String::from("username"),
        hostname: String::from("hostname"),
        servername: String::from("servername"),
        realname: String::from("real name is juan"),
    });

    assert_eq!(user, parse(line));
}

#[test]
fn parse_correcto_de_oper() {
    let line = String::from("OPER user password");
    let oper = Command::Oper(Oper {
        user: String::from("user"),
        password: String::from("password"),
    });

    assert_eq!(oper, parse(line));
}

#[test]
fn parse_correcto_de_quit() {
    let line = String::from("QUIT exit");
    let quit = Command::Quit(Quit {
        quit_message: Some(String::from("exit")),
    });

    assert_eq!(quit, parse(line));
}

#[test]
fn un_comando_que_no_lleva_prefijos_lo_ignora_si_hay_alguno() {
    let line = String::from(":pref PASS password");
    let pass = Command::Pass(Pass {
        password: String::from("password"),
    });
    assert_eq!(pass, parse(line));
}

#[test]
fn un_comando_que_con_insuficientes_params_devuelve_nothing() {
    let line = String::from("USER user");
    assert_eq!(Command::Nothing, parse(line));
}

#[test]
fn un_comando_desconocido_devuelve_nothing() {
    let line = String::from("UNKNOWN arg1");
    assert_eq!(Command::Nothing, parse(line));
}
