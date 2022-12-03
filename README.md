# 22C2-Subite-A-La-Papaneta

## Guía de Ejecución:
#### Servidor:
**cargo run --bin server config/config_sv.txt**  
'config_sv.txt' corresponde por defecto al archivo de setup del servidor <ins>principal</ins> de la red.  
Los servidores <ins>secundarios</ins> que se conecten al servidor principal deberán ser ejecutados con el archivo 'config_sv_secundario.txt' en su lugar.  


#### Cliente:
**cargo run --bin interface**  


## Conexión a un servidor:
Una vez corriendo por lo menos un servidor, un cliente puede unirse a este ingresando la dirección IP del servidor al que desee unirse y su puerto.  
####Notas:
127.0.0.1 es la IP para establecer conexion con el localhost  
7878 es el puerto aceptado por defecto