cargo: 
	cargo build --release
	cargo clippy --release

clippy: 
	clear
	cargo clippy

serv:
	cargo run --bin server --release $(PAR)

int:
	cargo run --bin interface

cov: 
	cargo llvm-cov --coverage-watermark=80,10 --html
	open target/llvm-cov/html/index.html
	rm -f default_*
