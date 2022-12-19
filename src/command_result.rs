//! Command Results according to the IRC protocol
use std::fmt::Display;

pub fn ok() -> CommandResult {
    CommandResult {
        code: 100,
        name: "OK".to_string(),
        description: "".to_string(),
    }
}

pub fn err_notimplemented() -> CommandResult {
    CommandResult {
        code: 900,
        name: "ERR_NOTIMPLEMENTED".to_string(),
        description: ":Feature not implemented".to_string(),
    }
}

pub fn err_nopassword() -> CommandResult {
    CommandResult {
        code: 901,
        name: "ERR_NOPASSWORD".to_string(),
        description: ":Password is not set".to_string(),
    }
}

pub fn err_nonickname() -> CommandResult {
    CommandResult {
        code: 902,
        name: "ERR_NONICKNAME".to_string(),
        description: ":Nickname is not set".to_string(),
    }
}
pub fn err_nousername() -> CommandResult {
    CommandResult {
        code: 903,
        name: "ERR_NOUSERNAME".to_string(),
        description: ":Username is not set".to_string(),
    }
}

pub fn err_noclient() -> CommandResult {
    CommandResult {
        code: 904,
        name: "ERR_NOCLIENT".to_string(),
        description: ":Client is None".to_string(),
    }
}

pub fn end_connection() -> CommandResult {
    CommandResult {
        code: 905,
        name: "QUIT".to_string(),
        description: "".to_string(),
    }
}

pub fn err_badchannelkey(channel_name: String) -> CommandResult {
    CommandResult {
        code: 475,
        name: "ERR_BADCHANNELKEY".to_string(),
        description: format!("{channel_name} :Cannot join channel (+k)"),
    }
}
pub fn err_toomanytargets(target: String) -> CommandResult {
    CommandResult {
        code: 407,
        name: "ERR_TOOMANYTARGETS".to_string(),
        description: format!("<{target}> :Duplicate recipients. No message delivered"),
    }
}
pub fn err_bannedfromchan(channel_name: String) -> CommandResult {
    CommandResult {
        code: 474,
        name: "ERR_BANNEDFROMCHAN".to_string(),
        description: format!("{channel_name} :Cannot join channel (+b)"),
    }
}
pub fn err_useronchannel(nick: String, channel: String) -> CommandResult {
    CommandResult {
        code: 443,
        name: "ERR_USERONCHANNEL".to_string(),
        description: format!("{nick} {channel} :is already on channel"),
    }
}
pub fn rpl_inviting(nick: String, channel: String) -> CommandResult {
    CommandResult {
        code: 341,
        name: "RPL_INVITING".to_string(),
        description: format!("{channel} {nick}"),
    }
}
pub fn err_cannotsendtochan(channel_name: String) -> CommandResult {
    CommandResult {
        code: 404,
        name: "ERR_CANNOTSENDTOCHAN".to_string(),
        description: format!("{channel_name} :Cannot send to channel"),
    }
}

pub fn err_notoplevel() -> CommandResult {
    CommandResult {
        code: 413,
        name: "ERR_NOTOPLEVEL".to_string(),
        description: "<mask> :No toplevel domain specified".to_string(),
    }
}
pub fn err_inviteonlychan(channel_name: String) -> CommandResult {
    CommandResult {
        code: 473,
        name: "ERR_INVITEONLYCHAN".to_string(),
        description: format!("{channel_name} :Cannot join channel (+i)"),
    }
}
pub fn err_nooperhost() -> CommandResult {
    CommandResult {
        code: 491,
        name: "ERR_NOOPERHOST".to_string(),
        description: ":No O-lines for your host".to_string(),
    }
}
pub fn err_passwdmismatch() -> CommandResult {
    CommandResult {
        code: 464,
        name: "ERR_PASSWDMISMATCH".to_string(),
        description: ":Password incorrect".to_string(),
    }
}
pub fn err_badchanmask() -> CommandResult {
    CommandResult {
        code: 476,
        name: "ERR_BADCHANMASK".to_string(),
        description: "".to_string(),
    }
}

pub fn err_nosuchchannel(channel_name: String) -> CommandResult {
    CommandResult {
        code: 403,
        name: "ERR_NOSUCHCHANNEL".to_string(),
        description: format!("{channel_name} :No such channel"),
    }
}
pub fn err_needmoreparams(cmd: String) -> CommandResult {
    CommandResult {
        code: 461,
        name: "ERR_NEEDMOREPARAMS".to_string(),
        description: format!("<{cmd}> :Not enough parameters"),
    }
}
pub fn err_writeerror(error_msg: String) -> CommandResult {
    CommandResult {
        code: 495,
        name: "ERR_WRITEERROR".to_string(),
        description: error_msg,
    }
}
pub fn err_readerror(error_msg: String) -> CommandResult {
    CommandResult {
        code: 496,
        name: "ERR_READERROR".to_string(),
        description: error_msg,
    }
}
pub fn err_notexttosend() -> CommandResult {
    CommandResult {
        code: 412,
        name: "ERR_NOTEXTTOSEND".to_string(),
        description: ":No text to send".to_string(),
    }
}
pub fn rpl_youreoper() -> CommandResult {
    CommandResult {
        code: 381,
        name: "RPL_YOUREOPER".to_string(),
        description: ":You are now an IRC operator".to_string(),
    }
}
pub fn err_nosuchnick(nick: String) -> CommandResult {
    CommandResult {
        code: 401,
        name: "ERR_NOSUCHNICK".to_string(),
        description: format!("{nick} :No such nick/channel"),
    }
}
pub fn err_invalidloginfile(line: String) -> CommandResult {
    CommandResult {
        code: 499,
        name: "ERR_INVALIDLOGINFILE".to_string(),
        description: format!("{line}: Invalid login file"),
    }
}
pub fn err_invalidpassword() -> CommandResult {
    CommandResult {
        code: 498,
        name: "ERR_INVALIDPASSWORD".to_string(),
        description: "Invalid password".to_string(),
    }
}
pub fn err_nickcollision(nick: String) -> CommandResult {
    CommandResult {
        code: 436,
        name: "ERR_NICKCOLLISION".to_string(),
        description: format!("{nick} :Nickname collision KILL"),
    }
}
pub fn rpl_away(nick: String, away_msg: String) -> CommandResult {
    CommandResult {
        code: 301,
        name: "RPL_AWAY".to_string(),
        description: format!("{nick} :{away_msg}"),
    }
}
pub fn err_erroneusnickname(nick: String) -> CommandResult {
    CommandResult {
        code: 432,
        name: "ERR_ERRONEUSNICKNAME".to_string(),
        description: format!("{nick} :Erroneus nickname"),
    }
}
pub fn err_alreadyregistred() -> CommandResult {
    CommandResult {
        code: 462,
        name: "ERR_ALREADYREGISTRED".to_string(),
        description: ":You may not reregister".to_string(),
    }
}
pub fn err_unknownmode(character: String) -> CommandResult {
    CommandResult {
        code: 472,
        name: "ERR_UNKNOWNMODE".to_string(),
        description: format! {"<{character}> :is unknown mode char to me"},
    }
}
pub fn err_chanoprivsneeded(channel: String) -> CommandResult {
    CommandResult {
        code: 482,
        name: "ERR_CHANOPRIVSNEEDED".to_string(),
        description: format! {"<{channel}> :You're not channel operator"},
    }
}
pub fn rpl_banlist(channel: String, banmask: String) -> CommandResult {
    CommandResult {
        code: 367,
        name: "RPL_BANLIST".to_string(),
        description: format! {"<{channel}> <{banmask}>"},
    }
}
pub fn rpl_endofbanlist(channel: String) -> CommandResult {
    CommandResult {
        code: 368,
        name: "RPL_ENDOFBANLIST".to_string(),
        description: format! {"<{channel}> :End of channel ban list"},
    }
}
pub fn rpl_channelmodeis(channel: String, modes: String) -> CommandResult {
    CommandResult {
        code: 324,
        name: "RPL_CHANNELMODEIS".to_string(),
        description: format! {"<{channel}> :{modes}"},
    }
}
pub fn rpl_umodeis(modes: String) -> CommandResult {
    CommandResult {
        code: 221,
        name: "RPL_UMODEIS".to_string(),
        description: format! {"<{modes}>"},
    }
}
pub fn err_umodeunknownflag() -> CommandResult {
    CommandResult {
        code: 501,
        name: "ERR_UMODEUNKNOWNFLAG".to_string(),
        description: ":Unknown MODE flag".to_string(),
    }
}
pub fn err_norecipient() -> CommandResult {
    CommandResult {
        code: 411,
        name: "ERR_NORECIPIENT".to_string(),
        description: ":No recipient given".to_string(),
    }
}
pub fn err_notonchannel(channel_name: String) -> CommandResult {
    CommandResult {
        code: 442,
        name: "ERR_NOTONCHANNEL".to_string(),
        description: format!("{channel_name} :You're not on that channel"),
    }
}
pub fn err_noprivileges() -> CommandResult {
    CommandResult {
        code: 481,
        name: "ERR_NOPRIVILEGES".to_string(),
        description: ":Permission Denied- You're not an IRC operator".to_string(),
    }
}
pub fn err_keyset(channel: String) -> CommandResult {
    CommandResult {
        code: 467,
        name: "ERR_KEYSET".to_string(),
        description: format!("<{channel}> :Channel key already set"),
    }
}
pub fn err_wildtoplevel() -> CommandResult {
    CommandResult {
        code: 414,
        name: "ERR_WILDTOPLEVEL".to_string(),
        description: "<mask> :Wildcard in toplevel domain".to_string(),
    }
}
pub fn err_toomanychannels(channel_name: String) -> CommandResult {
    CommandResult {
        code: 405,
        name: "ERR_TOOMANYCHANNELS".to_string(),
        description: format!("{channel_name} :You have joined too many channels"),
    }
}
pub fn err_nicknameinuse(nick: String) -> CommandResult {
    CommandResult {
        code: 433,
        name: "ERR_NICKNAMEINUSE".to_string(),
        description: format!("{nick} :Nickname is already in use"),
    }
}
pub fn err_channelisfull(channel_name: String) -> CommandResult {
    CommandResult {
        code: 471,
        name: "ERR_CHANNELISFULL".to_string(),
        description: format!("{channel_name} :Cannot join channel (+l)"),
    }
}
pub fn err_nonicknamegiven() -> CommandResult {
    CommandResult {
        code: 431,
        name: "ERR_NONICKNAMEGIVEN".to_string(),
        description: ":No nickname given".to_string(),
    }
}

pub fn rpl_liststart() -> CommandResult {
    CommandResult {
        code: 321,
        name: "RPL_LISTSTART".to_string(),
        description: "Channel :Users Name".to_string(),
    }
}
pub fn rpl_youwerekicked(channel: String, message: String) -> CommandResult {
    CommandResult {
        code: 930,
        name: "RPL_YOUWEREKICKED".to_string(),
        description: format!("{channel}: {message}"),
    }
}
pub fn rpl_list(channel_name: String, visibility: String, topic: String) -> CommandResult {
    CommandResult {
        code: 322,
        name: "RPL_LIST".to_string(),
        description: format!("{channel_name} <# {visibility}> :{topic}"),
    }
}

pub fn rpl_listend() -> CommandResult {
    CommandResult {
        code: 323,
        name: "RPL_LISTEND".to_string(),
        description: ":End of /LIST".to_string(),
    }
}

pub fn rpl_namreply(channel_name: String, nicknames: Vec<String>) -> CommandResult {
    let mut description = channel_name + " :";
    for nick in &nicknames {
        description.push('@');
        description.push_str(nick);
        description.push(' ');
    }

    CommandResult {
        code: 353,
        name: "RPL_NAMREPLY".to_string(),
        description,
    }
}

pub fn rpl_youwereinvited(channel_name: String, inviter: String) -> CommandResult {
    CommandResult {
        code: 929,
        name: "RPL_YOUWEREINVITED".to_string(),
        description: format!("{inviter} has invited you to channel {channel_name}"),
    }
}

pub fn rpl_endofnames(channel_name: String) -> CommandResult {
    CommandResult {
        code: 366,
        name: "RPL_ENDOFNAMES".to_string(),
        description: format!("{channel_name} :End of /NAMES list"),
    }
}

pub fn rpl_notopic(channel_name: String) -> CommandResult {
    CommandResult {
        code: 331,
        name: "RPL_NOTOPIC".to_string(),
        description: format!("{channel_name} :No topic is set"),
    }
}

pub fn rpl_topic(channel_name: String, topic: String) -> CommandResult {
    CommandResult {
        code: 332,
        name: "RPL_TOPIC".to_string(),
        description: format!("{channel_name} : {topic}"),
    }
}

pub fn err_unknowncommand() -> CommandResult {
    CommandResult {
        code: 421,
        name: "ERR_UNKNOWNCOMMAND".to_string(),
        description: "<command> :Unknown command".to_string(),
    }
}

pub fn rpl_whoreply(nickname: String) -> CommandResult {
    CommandResult {
        code: 377,
        name: "RPL_WHOREPLY".to_string(),
        description: format!("@{nickname}"),
    }
}
pub fn rpl_endofwho() -> CommandResult {
    CommandResult {
        code: 315,
        name: "RPL_ENDOFWHO".to_string(),
        description: "<name> :End of /WHO list".to_string(),
    }
}

pub fn rpl_whoisreply(uinfo: String) -> CommandResult {
    CommandResult {
        code: 377,
        name: "RPL_WHOISREPLY".to_string(),
        description: uinfo,
    }
}
pub fn rpl_whoisuser(nick: String, user: String, hostn: String, realn: String) -> CommandResult {
    CommandResult {
        code: 311,
        name: "RPL_WHOISUSER".to_string(),
        description: format!("<{nick}> <{user}> <{hostn}> * :<{realn}>"),
    }
}
pub fn rpl_whoisserver(nick: String, server: String, sinfo: String) -> CommandResult {
    CommandResult {
        code: 312,
        name: "RPL_WHOISSERVER".to_string(),
        description: format!("<{nick}> <{server}>  :<{sinfo}>"),
    }
}
pub fn rpl_whoisoperator(nick: String) -> CommandResult {
    CommandResult {
        code: 313,
        name: "RPL_WHOISOPERATOR".to_string(),
        description: format!("<{nick}> :is an IRC operator"),
    }
}
pub fn rpl_whoisidle(nick: String, integer: i32) -> CommandResult {
    CommandResult {
        code: 317,
        name: "RPL_WHOISIDLE".to_string(),
        description: format!("<{nick}> <{integer}>  :seconds idle"),
    }
}
pub fn rpl_whoischannels(nick: String, chan: String) -> CommandResult {
    CommandResult {
        code: 319,
        name: "RPL_WHOISCHANNELS".to_string(),
        description: format!("<{nick}> :<{chan}> "),
    }
}

pub fn rpl_endofwhois() -> CommandResult {
    CommandResult {
        code: 315,
        name: "RPL_ENDOFWHOIS".to_string(),
        description: "<name> :End of /WHOIS list".to_string(),
    }
}

pub fn rpl_unaway() -> CommandResult {
    CommandResult {
        code: 305,
        name: "RPL_UNAWAY".to_string(),
        description: "You are no longer marked as being away".to_string(),
    }
}

pub fn rpl_nowaway() -> CommandResult {
    CommandResult {
        code: 306,
        name: "RPL_NOWAWAY".to_string(),
        description: "You have been marked as being away".to_string(),
    }
}
pub fn err_notlogged() -> CommandResult {
    CommandResult {
        code: 800,
        name: "ERR_NOTLOGGED".to_string(),
        description: "You are not logged in, you can't use this command".to_string(),
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct CommandResult {
    pub code: u32,
    pub name: String,
    pub description: String,
}

impl Display for CommandResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = format!("({}) {}: {}", self.code, self.name, self.description);
        writeln!(f, "{}", string)
    }
}

impl CommandResult {
    pub fn is_quit(&self) -> bool {
        self.code == end_connection().code
    }
    pub fn is_ok(&self) -> bool {
        self.code == ok().code
    }
    pub fn is_err(&self) -> bool {
        let error_codes: Vec<u32> = vec![
            800, 900, 901, 902, 903, 904, 475, 407, 474, 443, 404, 413, 473, 491, 464, 476, 403,
            461, 495, 496, 412, 401, 499, 498, 436, 432, 462, 472, 482, 501, 411, 442, 481, 467,
            414, 405, 433, 471, 431, 421, 800,
        ];
        error_codes.contains(&self.code)
    }
}
