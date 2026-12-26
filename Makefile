.PHONY: server test check import

# Cargo from rustup, even when it is not on PATH.
export PATH := $(HOME)/.cargo/bin:$(PATH)

server: ## Run the API at http://127.0.0.1:7788
	cd server && cargo run -- serve

test:
	cd server && cargo test --no-fail-fast

check: ## Format, lints and tests
	cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings
	$(MAKE) test

import: ## Copy LoopX's Creator history into ~/.cutroo (LoopX's files are only read)
	cd server && cargo run -- import
