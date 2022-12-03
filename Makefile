cargo: 
	cargo build
	cargo clippy

clippy: 
	clear
	cargo clippy

serv:
	cargo run --bin server

int:
	cargo run --bin interface