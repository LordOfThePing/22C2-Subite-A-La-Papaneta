# Proyecto IRC - Entrega Final

## Proyecto IRC (Internet Rust Chat)

### Subite A La Papaneta

### Integrantes:
- **Biach, Santiago**
- **Flynn, Pedro Andrés**
- **Moyano, Andrés Ricardo**
- **Papa, Franco**

---

## Agenda
1. **Pantallazo general**
   - ¿Qué es IRC?
   - Arquitectura
   - Entidades principales
   - Mensajes en IRC
     - Conexión y Registración
     - Intercambio de mensajes
     - Channels
   - Múltiples Servidores
   - Diagrama de Dependencias
   - Interfaz
   - Guía de ejecución 

---

## ¿Qué es IRC?
Protocolo de mensajería de texto diseñado para conversaciones grupales mediante el uso de canales, con soporte adicional para conversaciones uno a uno.

**Arquitectura tipo cliente-servidor**

---

## Objetivo
Crear un **cliente de IRC**, una plataforma de mensajería instantánea con una interfaz amigable que permita al usuario:
- Registrarse
- Elegir canales
- Enviar mensajes

**Inspirado en Discord**

---

## Entidades Principales
### Distribución de Responsabilidades
**Franco**

#### Server
```rust
loop {
    // Aceptar conexión TCP
    // Crear canales mpsc para ClientHandler
    // Instanciar ClientInfo en el repositorio
    // Crear ClientHandler en otro thread
    client_handler.handle_client(... client_id);
}
// Unir ClientHandlers inactivos
```

**Thread 1 - RUN**
```rust
// Crear ThreadPool
loop {
    // Escuchar conexiones en un nuevo hilo
    // Procesar comandos recibidos
    thread_pool.execute(move || {
        let results = parse(cmd).execute();
        if (!results[0].is_quit()) {
            sender.send(results);
        }
    });
}
```

**Thread 2 - LISTEN CONNECTIONS**

---

## Manejo de Errores Personalizados
### **BiblicalError**
```rust
pub struct BiblicalError {
    pub comment: Option<String>,
    pub info: String,
}

pub fn new<T: Error>(error: T, comment: &str) -> BiblicalError {
    BiblicalError {
        comment: Some(comment.to_string()),
        info: error.to_string(),
    }
}

impl Display for BiblicalError {
    format!("Error: {}, comment: {}", self.info, self.comment)
}
```

**Ejemplo en ejecución:**
```rust
pub fn execute(client_id: usize) {
    let clients = client_repository.read().map_err(|err| -> BE {
        BE::new(err, "Poisoned Client Repository")
    })?;

    let client = clients.get_client_by_id(client_id);
    client.invite();
}
```

---

## Repositorios
**ClientRepository**
```rust
pub trait ClientRepository {
    fn add_client(&mut self, new_client: ClientInfo) -> i32;
    fn set_password(&mut self, id: i32, password: String) -> bool;
    fn set_nickname(&mut self, id: i32, password: String) -> bool;
    fn set_username(&mut self, id: i32, username: String) -> bool;
    fn set_real_name(&mut self, id: i32, real_name: String) -> bool;
    fn get_client_by_id(&mut self, id: i32) -> Option<&ClientInfo>;
    fn remove_by_id(&mut self, id: i32, reason: String) -> Result<(), ()>;
}
```

**Otros Repositorios**
- **ServerRepository**
- **ChannelRepository**
- **ConnectionRepository**

---

## Manejo de Comandos
### **Command**
```rust
pub struct Command {
    pub executable: Box<dyn CommandType>,
    pub client_id: Option<i32>,
}

impl Command {
    pub fn execute(&self, server: Arc<Mutex<Server>>, repositories: *_repository) -> Result<Vec<CommandResult>, BE> {
        match &self.client_id {
            Some(c_id) => self.executable.execute(server, *c_id),
            _ => vec![cr::err_noclient()],
        }
    }
}
```

**CommandType**
```rust
pub trait CommandType {
    fn execute(&self, server: Arc<Mutex<Server>>, connection_id: usize, repositories: *_repository) -> Vec<CommandResult>;
    fn server_expects_response(&self) -> bool;
}
```

**CommandResult**
```rust
pub struct CommandResult {
    pub code: u32,
    pub name: String,
    pub description: String,
}

impl CommandResult {
    pub fn to_string(&self) -> String {
        format!("({}) {}: {}\n", self.code, self.name, self.description)
    }
}
```

---

## Manejo de Conexiones
**Client Handler**
```rust
fn client_to_server<R: Read>(self, stream_in: R, send_to_server: Sender, client_id: usize) {
    // Leer del Stream
    // Si está vacío, notificar error de conexión y salir
    // Si hay datos, enviarlos al servidor
    send_to_server.send((client_id as usize, msg.clone()));
}

fn server_to_client<W: Write>(&self, mut stream_out: W, read_from_server: Receiver<ServerResponse>, client_id: usize) {
    // Leer respuesta del servidor
    // Si el servidor pide finalizar la conexión, salir
    // En caso contrario, escribir en el stream de salida
    stream_out.write_all(message.as_bytes());
}
```

---

## Múltiples Servidores
**Objetivos:**
- Permitir la comunicación entre clientes conectados a distintos servidores.
- Implementar un **Spanning Tree** para sincronización de datos.

**Mantenimiento:**
- Todos los servidores deben mantener información actualizada.
- Broadcast de comandos para reflejar cambios en la red.

**Tipos de Comandos:**
- Comandos de modificación de red.
- Comandos de información.
- Comandos de comunicación (usuario/canal).

---

## Interfaz Gráfica
La interfaz fue desarrollada con **GTK** utilizando la herramienta **GLADE**.

```rust
// Cargar archivos de GLADE
// Crear pipe glib::MainContext:Channel
// Vincular botones para enviar eventos a la pipe
// Esperar eventos y reaccionar a ellos
```

## Guía de Ejecución:
#### Servidor:
cargo run --bin server config/config_sv.txt
'config_sv.txt' corresponde por defecto al archivo de setup del servidor <ins>principal</ins> de la red.
Los servidores <ins>secundarios</ins> que se conecten al servidor principal deberán ser ejecutados con el archivo 'config_sv_secundario.txt' en su lugar.



#### Cliente:
cargo run --bin interface


### Conexión a un servidor:
Una vez corriendo por lo menos un servidor, un cliente puede unirse a este ingresando la dirección IP del servidor al que desee unirse y su puerto.
####Notas:
127.0.0.1 es la IP para establecer conexion con el localhost
7878 es el puerto aceptado por defecto
