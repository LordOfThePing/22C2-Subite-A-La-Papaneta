cargo: 
	cargo build
	cargo clippy

clippy: 
	clear
	cargo clippy

serv:
	cargo run --bin server $(PAR)

int:
	cargo run --bin interface