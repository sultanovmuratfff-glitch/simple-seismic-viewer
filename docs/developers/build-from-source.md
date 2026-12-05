# Build from source

Simple Seismic Viewer is a standard Cargo workspace (Rust 2021 edition).

## Prerequisites

- **Rust toolchain:** Install via [rustup](https://rustup.rs/) (stable Rust 1.85+ recommended).
- **C/C++ build tools** (required by the `zfp` compression codec inside `zarrs`):
  - **macOS:** `xcode-select --install` and `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (C++ workload) + `cmake`

## Build & run

```bash
cargo build --release --locked
cargo run --release
```

## Verification commands

Run all checks before submitting a Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Previewing documentation locally

Documentation is built with **MkDocs Material**. The helper script sets up an isolated `.venv-docs` automatically and serves on port `4400`:

```bash
make docs-serve
# or:
./scripts/serve-docs.sh
```

To run a strict build check (fails on broken links or nav errors):

```bash
make docs-build
```

## Migrating from `ViscopuppyViewer`

If you previously ran legacy `ViscopuppyViewer` builds, Simple Seismic Viewer automatically performs a one-time non-destructive migration of `config_v2.txt`, `profiles.json`, disk cache, and OS Keychain secrets on first launch.
