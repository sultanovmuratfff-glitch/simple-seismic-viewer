VERSION ?= $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
TARGET ?= all
MACOS_ARCH ?= arm64
OUT_DIR ?= dist

DOCS_PORT ?= 4400

.PHONY: check test release docs-build docs-serve clean

check:
	cargo check --locked

test:
	cargo test --locked

release:
	./scripts/build-release.sh --target "$(TARGET)" --version "$(VERSION)" --macos-arch "$(MACOS_ARCH)" --out "$(OUT_DIR)"

docs-build:
	./scripts/serve-docs.sh --build

docs-serve:
	./scripts/serve-docs.sh --port "$(DOCS_PORT)"

clean:
	rm -rf "$(OUT_DIR)"
	cargo clean
