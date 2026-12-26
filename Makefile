.PHONY: start dev setup server test check import

# Another port: make start PORT=8000
PORT ?= 7788

# Cargo from rustup, even when it is not on PATH.
export PATH := $(HOME)/.cargo/bin:$(PATH)

start: setup ## Build everything and serve http://127.0.0.1:7788
	cd web && npm run build
	cd server && cargo run -- serve --port $(PORT)

# Stops at once when the port is taken: the page would talk to whatever runs there.
dev: setup ## The same with live reload of the page, at http://localhost:5173
	@if nc -z 127.0.0.1 $(PORT) 2>/dev/null; then \
	  echo "Port $(PORT) is in use. Stop what runs there, or use: make dev PORT=8000"; exit 1; fi
	@(cd server && exec cargo run -- serve --port $(PORT) --dev-origin http://localhost:5173) & server=$$!; \
	trap 'kill $$server 2>/dev/null' EXIT INT TERM; \
	cd web && CUTROO_PORT=$(PORT) npm run dev

setup: web/node_modules/.package-lock.json ## Install the page's packages

web/node_modules/.package-lock.json: web/package-lock.json
	cd web && npm ci --no-fund --no-audit
	@touch $@

server: ## Run only the API
	cd server && cargo run -- serve --port $(PORT)

test: setup
	cd server && cargo test --no-fail-fast
	cd web && npm test

check: setup ## Format, lints, types, tests and build
	cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings
	cd web && npm run build
	$(MAKE) test

import: ## Copy LoopX's Creator history into ~/.cutroo (LoopX's files are only read)
	cd server && cargo run -- import
