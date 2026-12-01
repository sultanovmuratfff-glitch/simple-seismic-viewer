VERSION ?= $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
TARGET ?= all
MACOS_ARCH ?= arm64
OUT_DIR ?= dist

.PHONY: check test release clean

check:
	cargo check --locked

test:
	cargo test --locked

release:
	./scripts/build-release.sh --target "$(TARGET)" --version "$(VERSION)" --macos-arch "$(MACOS_ARCH)" --out "$(OUT_DIR)"

clean:
	rm -rf "$(OUT_DIR)"
	cargo clean
