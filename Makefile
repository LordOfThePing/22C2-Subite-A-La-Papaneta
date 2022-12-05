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

cov: 
	cargo llvm-cov --coverage-watermark=80,10 --html
	open target/llvm-cov/html/index.html
	rm -f default_*
