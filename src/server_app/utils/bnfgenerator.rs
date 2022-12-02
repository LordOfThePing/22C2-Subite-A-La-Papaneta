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

    println!("{:?}",ret);
    ret
}

pub fn pass_msg(password: &str) -> String {
    let ret = format!("PASS {}\n", password.to_string());
    println!("{:?}",ret);
    ret
}

pub fn away_msg(password: &str) -> String {
    let ret = format!("PASS {}\n", password.to_string());
    println!("{:?}",ret);
    ret
}

pub fn user_msg(prefix: &str, username: &str, hostname: &str,servername: &str,realname: &str) -> String {
    let ret = match prefix.len(){
        0 => {
            format!("USER {} {} {} {}\n",
                username.to_string(),
                hostname.to_string(),
                servername.to_string(),
                realname.to_string())
        }
        _ => {
            format!(":{} USER {} {} {} {}\n",
                prefix.to_string(),
                username,
                hostname.to_string(),
                servername.to_string(),
                realname.to_string())
        }
    };

    println!("{:?}",ret);
    ret
}


