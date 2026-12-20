.PHONY: fmt test run build clean release exec m3

fmt:
	cargo fmt

test: fmt
	cargo test

run: test
	cargo run

build: test
	cargo build

clean:
	cargo clean

release: test
	cargo build --release --color=always

exec:
	./target/release/$(shell basename $(CURDIR)) -y $(y) -m $(m)

# Speed-optimized Apple M3 build: dist/todos-cli + dist/templates/
# (templates are also embedded into the binary itself).
m3: test
	bash scripts/build-m3.sh

