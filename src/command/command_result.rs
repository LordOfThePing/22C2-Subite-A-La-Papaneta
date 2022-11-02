static OK: u32 = 200;
static ERR_NEEDMOREPARAMS: u32 = 500;
static ERR_UNKNOWNCMD: u32 = 501;
pub static ERR_NULL_CLIENT: u32 = 502;
pub static ERR_NOT_IMPLEMENTED: u32 = 600;

pub mod pass {
    pub static OK: u32 = super::OK;
    pub static ERR_NEEDMOREPARAMS: u32 = super::ERR_NEEDMOREPARAMS; //*
    pub static ERR_ALREADYREGISTRED: u32 = 2; //*
}
pub mod quit {
    pub static OK: u32 = super::OK;
}
pub mod nick {
    pub static OK: u32 = super::OK;
    pub static ERR_NONICKNAMEGIVEN: u32 = super::ERR_NEEDMOREPARAMS; //*
    pub static ERR_NICKNAMEINUSE: u32 = 2;
    pub static ERR_ERRONEUSNICKNAME: u32 = 3;
    pub static ERR_NICKCOLLISION: u32 = 4;
    pub static ERR_NOPASSWORD: u32 = 5;
}
pub mod user {
    pub static OK: u32 = super::OK;
    pub static ERR_NEEDMOREPARAMS: u32 = super::ERR_NEEDMOREPARAMS; //*
    pub static ERR_ALREADYREGISTRED: u32 = 2; //*
    pub static ERR_NONICKNAME: u32 = 3;
    pub static ERR_NOPASSWORD: u32 = 4;
}
pub mod oper {
    pub static OK: u32 = super::OK;
    pub static ERR_NEEDMOREPARAMS: u32 = super::ERR_NEEDMOREPARAMS;
    pub static ERR_NOOPERHOST: u32 = 2;
    pub static RPL_YOUREOPER: u32 = 3;
    pub static ERR_PASSWDMISMATCH: u32 = 4;
    pub static ERR_NOPASSWORD: u32 = 5;
    pub static ERR_NONICKNAME: u32 = 6;
    pub static ERR_NOUSERNAME: u32 = 7;
}
pub mod join {
    pub static OK: u32 = super::OK;
    pub static ERR_NEEDMOREPARAMS: u32 = super::ERR_NEEDMOREPARAMS;
    pub static ERR_INVITEONLYCHAN: u32 = 2; //*
    pub static ERR_CHANNELISFULL: u32 = 3; //*
    pub static ERR_NOSUCHCHANNEL: u32 = 4;
    pub static RPL_TOPIC: u32 = 5; //*
    pub static ERR_BANNEDFROMCHAN: u32 = 6; //*
    pub static ERR_BADCHANNELKEY: u32 = 7; //*
    pub static ERR_BADCHANMASK: u32 = 8; //*
    pub static ERR_TOOMANYCHANNELS: u32 = 9; //*
}
pub mod part {
    pub static OK: u32 = super::OK;
    pub static ERR_NEEDMOREPARAMS: u32 = super::ERR_NEEDMOREPARAMS;
    pub static ERR_NOTONCHANNEL: u32 = 2;
    pub static ERR_NOSUCHCHANNEL: u32 = 3;
}

pub mod privmsg {
    pub static OK: u32 = super::OK;
    pub static ERR_NORECIPIENT: u32 = 1;
    pub static ERR_CANNOTSENDTOCHAN: u32 = 2;
    pub static ERR_WILDTOPLEVEL: u32 = 3;
    pub static ERR_NOSUCHNICK: u32 = 4;
    pub static RPL_AWAY: u32 = 5;
    pub static ERR_NOTEXTTOSEND: u32 = 6;
    pub static ERR_NOTOPLEVEL: u32 = 7;
    pub static ERR_TOOMANYTARGETS: u32 = 8;
}

pub mod nocmd {
    pub static ERR_UNKNOWNCMD: u32 = super::ERR_UNKNOWNCMD;
}

#[derive(Debug)]
pub enum CommandResult {
    Code(u32),
}

impl CommandResult {
    pub fn to_string(&self) -> String {
        match &self {
            CommandResult::Code(code) => {
                format!("{code}")
            }
        }
    }
}
