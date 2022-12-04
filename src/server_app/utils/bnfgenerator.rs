pub fn nick_msg(prefix: &str, nick: &str) -> String {
    let ret = match prefix.len(){
        0 => {
            format!("NICK {}\n",
                nick.to_string())
        }
        _ => {
            format!(":{} NICK {}\n",
                prefix.to_string(),
                nick.to_string())
        }
    };

    //println!("{:?}",ret);
    ret
}

pub fn pass_msg(password: &str) -> String {
    let ret = format!("PASS {}\n", password.to_string());
    //println!("{:?}",ret);
    ret
}

pub fn away_msg(prefix: &str, message: &str) -> String {
    let mut ret = match prefix.len() {
        0 => format!("AWAY"),
        _ => format!(":{prefix} AWAY"),
    };

    ret = match message.len(){
        0 => ret + "\n",
        _ => ret + " :" + &message + "\n",
    };

    //println!("{:?}",ret);
    ret
}

pub fn kick_msg(prefix: Option<String>, channels: Vec<String>, nicknames: Vec<String>, comment: Option<String>) -> String {
    let mut ret = match prefix {
        None => format!("KICK"),
        Some(pr) => format!(":{pr} KICK"),
    };

    for i in 0..channels.len(){
        if i != 0 {
            ret += ","
        } else {
            ret += " "
        }
        ret = ret + channels[i].as_str()
    }

    for i in 0..nicknames.len(){
        if i != 0 {
            ret += ","
        } else {
            ret += " "
        }
        ret = ret + nicknames[i].as_str()
    }

    if let Some(c) = comment {
        ret = ret + " :" + c.as_str();
    }

    ret += "\n";

    ret
}
pub fn quit_msg(prefix: &str, message: &str) -> String {
    let mut ret = match prefix.len() {
        0 => format!("QUIT"),
        _ => format!(":{prefix} QUIT"),
    };

    ret = match message.len(){
        0 => ret + "\n",
        _ => ret + " :" + &message + "\n",
    };

    //println!("{:?}",ret);
    ret
}


pub fn invite_msg(prefix: &str, nickname: &str, channel:&str) -> String {
    let mut ret = match prefix.len() {
        0 => format!(":{prefix} INVITE {nickname} {channel}"),
        _ => format!("INVITE {nickname} {channel}")
    };
    ret
}

pub fn join_msg(prefix: &str, channels: Vec<String>, keys: Vec<String>) -> String {
    let mut ret = match prefix.len() {
        0 => format!("JOIN"),
        _ => format!(":{prefix} JOIN"),
    };

    for i in 0..channels.len(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + channels[i].as_str()
    }

    for i in 0..keys.len(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + keys[i].as_str()
    }

    ret += "\n";

    //println!("{:?}",ret);
    ret
}
pub fn part_msg(prefix: &str, channels: Vec<String>)-> String {
    let mut ret = match prefix.len() {
        0 => format!("PART"),
        _ => format!(":{prefix} PART"),
    };

    for i in 0..channels.len(){
        if i != 0 {
            ret += ","
        }
        ret = ret + " " + channels[i].as_str()
    }
    ret += "\n";

    //println!("{:?}",ret);
    ret
}
pub fn user_msg(prefix: &str, username: &str, hostname: &str,servername: &str,realname: &str) -> String {
    let ret = match prefix.len(){
        0 => {
            format!("USER {} {} {} :{}\n",
                username.to_string(),
                hostname.to_string(),
                servername.to_string(),
                realname.to_string())
        }
        _ => {
            format!(":{} USER {} {} {} :{}\n",
                prefix.to_string(),
                username,
                hostname.to_string(),
                servername.to_string(),
                realname.to_string())
        }
    };

    //println!("{:?}",ret);
    ret
}

pub fn channel_mode_msg(channel_name: &str, flag: &str, arg: &str) -> String {
    let mut ret = format!("MODE {channel_name} {flag}");
    match arg.len(){
        0 => {ret += "\n"},
        _ => {ret = ret + " " + arg + "\n"}
    }
    //println!("{:?}",ret);
    ret
}

pub fn user_mode_msg(prefix: &str, nickname: &str, flag: &str) -> String {
    let ret = match prefix.len(){
        0 => format!("MODE {nickname} {flag}\n"),
        _ => format!(":{prefix} MODE {nickname} {flag}\n"),
    };
    ret
}

pub fn topic_msg(prefix: &str, channel_name: &str, topic: Option<String>) -> String {
    let topic_broadcast = match topic {
        Some(t) => " ".to_owned() + t.as_str(),
        None => "".to_string()
    };
    let ret = match prefix.len(){
        0 => {
            format!("TOPIC {}{}\n",
            channel_name,
            &topic_broadcast)

        }
        _ => {
            format!(":{} TOPIC {}{}\n",
                prefix,
                channel_name,
                topic_broadcast)
        }
    };

    ret
}
