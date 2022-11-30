/*use crate::command_result::{self as cr, CommandResult};

pub struct Mode {
    private: bool,
    secret: bool,
    invite_only: bool,
    moderated: bool,
    topic_settable_by_op_only: bool,
}

impl Mode {
    pub fn default_mode() -> Mode {
        Mode {
            private: false,
            secret: false,
            invite_only: false,
            moderated: false,
            topic_settable_by_op_only: false,
        }
    }

    pub fn list_channel(&self, channel_name: String, topic: String, user_in_channel: bool) -> Option<CommandResult> {
        if !user_in_channel {
            if self.secret {
                return None
            } else if self.private {
                return Some(cr::rpl_list("PRV".to_string(), "".to_string()))
            }
        }
        Some(cr::rpl_list(channel_name, topic))
    }

    pub fn set_private(&mut self, value: bool){
        self.private = value;
    }
    
    pub fn set_secret(&mut self, value: bool){
        self.secret = value;
    }
    
    pub fn set_invite_only(&mut self, value: bool){
        self.invite_only = value;
    }
    
    pub fn set_moderated(&mut self, value: bool){
        self.moderated = value;
    }
    
    pub fn set_topic_change_oper_only(&mut self, value: bool){
        self.topic_settable_by_op_only = value;
    }
}*/