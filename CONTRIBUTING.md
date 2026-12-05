# Contributing to Simple Seismic Viewer

Thank you for your interest in contributing to **Simple Seismic Viewer**!

## Development Workflow

1. Fork the repository and create a feature branch from `main`:
   ```bash
   git checkout -b feat/my-change
   ```
2. Make your changes and verify formatting, lints, compilation, and tests:
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
3. Run the application locally to verify UI changes:
   ```bash
   cargo run --release
   ```
4. Commit your changes with clear, descriptive Conventional Commit messages and open a Pull Request against `main`.

## Documentation

Documentation is built with **MkDocs Material** (`mkdocs.yml` + `docs/`).

- Preview locally on port `4400`:
  ```bash
  make docs-serve
  ```
- Run a strict link & navigation check before committing:
  ```bash
  make docs-build
  ```
- Keep user-facing pages (`Get started`, `Workflows`, `Reference`, `Help`) free of developer jargon; place internal architecture details in `docs/developers/architecture.md`. See `docs/developers/contributing.md` for full authoring guidelines.

## Code Style

- Follow standard `rustfmt` formatting and `.editorconfig` rules.
- Keep platform-specific code gated behind `#[cfg(target_os = "...")]` so Linux, Windows, and macOS builds continue to compile cleanly.
- Do not commit large sample SEG-Y / Zarr / MDIO datasets, `.idx` cache files, secrets, or generated build artifacts.
