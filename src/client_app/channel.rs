

pub struct Channel{
    pub name: String,
    pub log: Vec<String>//Podria cambiar en el futuro
}
impl Channel{
    pub fn new(name: String) -> Channel {
        Channel{
            name,
            log: vec![]
        }
    }
    pub fn add_to_log(&mut self, message: String) {
        self.log.push(message);
    }
    pub fn get_log(&self) -> &Vec<String>{
        //El log podria ser la direc de un archivo de txt.
        &self.log
    }
}