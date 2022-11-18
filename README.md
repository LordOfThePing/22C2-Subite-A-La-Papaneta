# 22C2-Subite-A-La-Papaneta

## Guía de Ejecución:
#### Servidor:
**cargo run --bin server config/config_sv.txt**  
Se puede reemplazar el archivo de configuración por defecto por uno customizado si se desease.

#### Cliente:
**cargo run --bin interface**  


## Conexión a un servidor:
Una vez corriendo un servidor, un cliente puede unirse a este ingresando la dirección IP del servidor y su puerto.
####Notas:
127.0.0.1 es la IP para establecer conexion con el localhost  
7878 es el puerto aceptado por defecto