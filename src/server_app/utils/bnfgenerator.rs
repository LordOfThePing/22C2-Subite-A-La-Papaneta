//! Used to create valid BNF strings from their command parameters
pub fn nick_msg(prefix: &str, nick: &str) -> String {
    

    //println!("{:?}",ret);
    match prefix.len(){
        0 => {
            format!("NICK {}\n",
                nick)
        }
        _ => {
            format!(":{} NICK {}\n",
                prefix,
                nick)
        }
    }
}

pub fn pass_msg(password: &str) -> String {
    let ret = format!("PASS {}\n", password);
    //println!("{:?}",ret);
    ret
}

pub fn away_msg(prefix: &str, message: &str) -> String {
    let mut ret = match prefix.len() {
        0 => "AWAY".to_string(),
        _ => format!(":{prefix} AWAY"),
    };

    ret = match message.len(){
        0 => ret + "\n",
        _ => ret + " :" + message + "\n",
    };

    //println!("{:?}",ret);
    ret
}
pub fn oper_msg(prefix: Option<String>, user: String, pass: String) -> String {
    let mut ret = match prefix {
        None => "OPER".to_string(),
        Some(p) => format!(":{p} OPER"),
    };

    ret = ret + " " + user.as_str() + " " + pass.as_str() + "\n"; 
    ret
}

pub fn kick_msg(prefix: Option<String>, channels: Vec<String>, nicknames: Vec<String>, comment: Option<String>) -> String {
    let mut ret = match prefix {
        None => "KICK".to_string(),
        Some(pr) => format!(":{pr} KICK"),
    };

    for (i, str) in channels.iter().enumerate(){
        if i != 0 {
            ret += ","
        } else {
            ret += " "
        }
        ret += str.as_str()
    }

    for (i, str) in nicknames.iter().enumerate(){
        if i != 0 {
            ret += ","
        } else {
            ret += " "
        }
        ret += str.as_str()
    }

    if let Some(c) = comment {
        ret = ret + " :" + c.as_str();
    }

    ret += "\n";

    ret
}
pub fn quit_msg(prefix: &str, message: &str) -> String {
    let mut ret = match prefix.len() {
        0 => "QUIT".to_string(),
        _ => format!(":{prefix} QUIT"),
    };

    ret = match message.len(){
        0 => ret + "\n",
        _ => ret + " :" + message + "\n",
    };

    //println!("{:?}",ret);
    ret
}

pub fn squit_msg(prefix: Option<String>, quitting_server: &str ,comment: Option<String>) -> String {
    let mut ret = match prefix{
        None => format!("SQUIT {quitting_server}"),
        Some(prefix) => format!(":{prefix} SQUIT {quitting_server}"),
    };

    ret = match comment{
        None => ret + "\n",
        Some(comment) => ret + " :" + &comment + "\n",
    };

    //println!("{:?}",ret);
    ret
}

pub fn invite_msg(prefix: &str, nickname: &str, channel:&str) -> String {
    
    match prefix.len() {
        0 => format!("INVITE {nickname} {channel}\n"),
        _ => format!(":{prefix} INVITE {nickname} {channel}\n")
    }
}

pub fn join_msg(prefix: &str, channels: Vec<String>, keys: Vec<String>) -> String {
    let mut ret = match prefix.len() {
        0 => "JOIN".to_string(),
        _ => format!(":{prefix} JOIN"),
    };

    for (i, str) in channels.iter().enumerate(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + str.as_str()
    }

    for (i, str) in keys.iter().enumerate(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + str.as_str()
    }

    ret += "\n";

    //println!("{:?}",ret);
    ret
}
pub fn part_msg(prefix: &str, channels: Vec<String>)-> String {
    let mut ret = match prefix.len() {
        0 => "PART".to_string(),
        _ => format!(":{prefix} PART"),
    };

    for (i, str) in channels.iter().enumerate(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + str.as_str()
    }
    ret += "\n";

    //println!("{:?}",ret);
    ret
}
pub fn user_msg(prefix: &str, username: &str, hostname: &str,servername: &str,realname: &str) -> String {
    

    //println!("{:?}",ret);
    match prefix.len(){
        0 => {
            format!("USER {} {} {} :{}\n",
                username,
                hostname,
                servername,
                realname)
        }
        _ => {
            format!(":{} USER {} {} {} :{}\n",
                prefix,
                username,
                hostname,
                servername,
                realname)
        }
    }
}

pub fn channel_mode_msg(prefix: &str, channel_name: &str, flag: &str, arg: &str) -> String {
    let mut ret = match prefix.len() {
        0 => format!("MODE {channel_name} {flag}"),
        _ => format!(":{prefix} MODE {channel_name} {flag}")
    };

    match arg.len(){
        0 => {ret += "\n"},
        _ => {ret = ret + " " + arg + "\n"}
    }
    //println!("{:?}",ret);
    ret
}

pub fn user_mode_msg(prefix: &str, nickname: &str, flag: &str) -> String {
    
    match prefix.len(){
        0 => format!("MODE {nickname} {flag}\n"),
        _ => format!(":{prefix} MODE {nickname} {flag}\n"),
    }
}

pub fn topic_msg(prefix: &str, channel_name: &str, topic: Option<String>) -> String {
    let top = match topic {
        Some(s) => s, 
        None => String::new() 
    };

    match prefix.len(){
        0 => {
            format!("TOPIC {} {}\n",
            channel_name,
            top)

        }
        _ => {
            format!(":{} TOPIC {} {}\n",
                prefix,
                channel_name,
                top)
        }
    }
}
