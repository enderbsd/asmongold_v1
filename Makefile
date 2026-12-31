.DEFAULT_GOAL := help
SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
MAKEFLAGS += --no-builtin-rules
.SUFFIXES:

ifndef IN_NIX_SHELL
# Outside the dev shell: rerun each goal inside it (flake.nix), so local and CI use one toolchain.
Makefile: ;
%:
	@nix develop --command $(MAKE) --no-print-directory $@
else

NAME := tictactoe
ITCH_TARGET := enderbsd/asmongold-v1:web
VERSION = $$(git describe --tags --always --dirty)
PORT ?= 8000

DIST := dist
SITE := dist/site
ZIP := dist/$(NAME).zip
WASM := target/wasm32-unknown-unknown/release/$(NAME).wasm
EXE := target/x86_64-pc-windows-gnu/release/$(NAME).exe
# macroquad's JS loader ships in its crate; take the one matching the locked version.
MQ_JS = $$(dirname "$$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.name == "macroquad") | .manifest_path')")/js/mq_js_bundle.js

help: ## list targets
	@awk '/^[a-z-]+:.*##/ { name = $$0; sub(/:.*/, "", name); sub(/^.*## ?/, ""); printf "%-10s %s\n", name, $$0 }' Makefile

run: ## play natively
	cargo run --release

test: ## unit tests
	cargo test

lint: ## rustfmt and clippy, warnings fail
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

web: ## browser build in dist/site
	cargo build --release --target wasm32-unknown-unknown
	rm -rf dist/site
	mkdir -p dist/site
	cp web/index.html $(WASM) "$(MQ_JS)" dist/site/

serve: web ## serve dist/site on PORT=8000
	python3 -m http.server --directory dist/site $(PORT)

windows: ## Windows exe
	cargo build --release --target x86_64-pc-windows-gnu

zip: web windows ## the single itch.io upload: browser build plus Windows exe
	rm -f $(ZIP)
	cp $(EXE) dist/site/
	cd dist/site && zip -X -9 -q -r ../$(NAME).zip .
	@ls -l $(ZIP)

check: ## test dist zip against the jam's limits
	python3 -I scripts/check_zip.py $(ZIP)

ci: lint test zip check ## everything CI runs

publish: ## butler push dist zip to itch.io (needs BUTLER_API_KEY or butler login)
	butler push $(ZIP) $(ITCH_TARGET) --userversion "$(VERSION)"

clean: ##
	cargo clean
	rm -rf dist

.PHONY: help run test lint web serve windows zip check ci publish clean

endif
