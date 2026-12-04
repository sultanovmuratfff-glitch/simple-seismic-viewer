# Contributing to Simple Seismic Viewer

Thank you for your interest in contributing to **Simple Seismic Viewer**!

## Development Workflow

1. Fork the repository and create a feature branch from `main`:
   ```bash
   git checkout -b feat/my-change
   ```
2. Make your changes and verify formatting, lints, and compilation:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets
   cargo check
   ```
3. Run the application locally to verify UI changes:
   ```bash
   cargo run --release
   ```
4. Commit your changes with clear, descriptive messages and open a Pull Request against `main`.

## Code Style

- Follow standard `rustfmt` formatting and `.editorconfig` rules.
- Keep platform-specific code gated behind `#[cfg(target_os = "...")]` so Linux, Windows, and macOS builds continue to compile cleanly.
- Do not commit large sample SEG-Y datasets or generated build artifacts.
