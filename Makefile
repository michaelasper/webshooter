SHELL := /bin/bash

PYTHON ?= python
CARGO ?= cargo
WASM_PACK ?= wasm-pack
CHROMEDRIVER ?= $(PWD)/.bin/chromedriver
HTTP_PORT ?= 8080

.PHONY: build build-release serve fmt fmt-check lint test test-wasm clean

build:
	$(WASM_PACK) build --target web --dev

build-release:
	$(WASM_PACK) build --target web --release

serve:
	$(PYTHON) -m http.server $(HTTP_PORT)

fmt:
	$(CARGO) fmt

fmt-check:
	$(CARGO) fmt --all -- --check

lint:
	$(CARGO) clippy --all-targets -- -D warnings

test:
	$(CARGO) test

test-wasm:
	CHROMEDRIVER=$(CHROMEDRIVER) $(WASM_PACK) test --headless --chrome

clean:
	$(CARGO) clean
	rm -rf pkg
