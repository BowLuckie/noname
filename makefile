.PHONY: all run build clean test
.DEFAULT:  run

all: run

run:
	-cargo run -- --emit-tokens high --emit-ast high --color always ./examples/peter.un 

dump:
	-cargo run -- --emit-tokens high --emit-ast high --color always ./examples/main.un > out.txt 2>&1 
	cat out.txt


build:
	cargo build

clean:
	cargo clean

test:
	cargo test

suite:
	cargo build
	cargo test --all-targets
	cargo clippy --all-targets -- -D warnings
	cargo fmt --check
