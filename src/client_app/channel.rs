//! Models the channel from an user's perspective
pub struct Channel {
    pub name: String,
    pub log: Vec<String>, //Podria cambiar en el futuro
}
impl Channel {
    pub fn new(name: String) -> Channel {
        Channel { name, log: vec![] }
    }
    pub fn add_to_log(&mut self, message: String) {
        self.log.push(message);
    }
    pub fn get_log(&self) -> &Vec<String> {
        //El log podria ser la direc de un archivo de txt.
        &self.log
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn se_crea_correctamente() {
        let channel = Channel::new("Nombre".to_string());
        assert_eq!(channel.name, "Nombre".to_string());
        assert!(channel.log.is_empty());
    }
    #[test]
    fn se_agregan_logs_correctamente() {
        let mut channel = Channel::new("Nombre".to_string());
        channel.add_to_log("Mensaje".to_string());
        channel.add_to_log("Otro mensaje".to_string());
        assert_eq!(channel.get_log()[0], "Mensaje".to_string());
        assert_eq!(channel.get_log()[1], "Otro mensaje".to_string());
    }
}
