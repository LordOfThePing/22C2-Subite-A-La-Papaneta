pub enum Command {
    Pass,
    Nick,
    User,
    Oper,
    Quit,
    None,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    password: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Nick {
    nickname: String,
    hopcount: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct User {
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
pub struct None {
    errormsg: String,
}

pub fn parse(line: String) -> Command {
    Command::None
}
