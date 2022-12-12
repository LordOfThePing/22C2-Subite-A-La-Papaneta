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

int-debug-1: 
	cargo run --bin interface -- debug1
int-debug-2: 
	cargo run --bin interface debug2
int-debug-3: 
	cargo run --bin interface debug3

cov: 
	cargo llvm-cov --coverage-watermark=80,10 --html
	open target/llvm-cov/html/index.html
	rm -f default_*
