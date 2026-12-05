# Contributing & docs authoring

Contributions — bug fixes, SEG-Y / Zarr format improvements, UI polish, and documentation updates — are very welcome.

## Code workflow

1. Fork the repository and create a feature branch from `main`:
   ```bash
   git checkout -b feat/my-change
   ```
2. Follow standard `rustfmt` formatting and `.editorconfig` rules.
3. Keep platform-specific code gated behind `#[cfg(target_os = "...")]` so macOS, Linux, and Windows builds stay green.
4. Run all automated checks before opening a Pull Request:
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **Never commit** large seismic datasets (`.sgy`, `.segy`, `.zarr`, `.mdio`), `.idx` caches, or credentials.

## Documentation style guide

User-facing pages (`Get started`, `Workflows`, `Reference`, `Help`) are written **for practicing geophysicists**, not software engineers:

- Use domain terminology (*inline*, *crossline*, *time slice*, *survey*, *processing run*, *FWI iteration*).
- Keep implementation internals (`mmap`, `LRU`, `VPIDX001`, `statsV1`, `CancelToken`) inside **For developers → Architecture**.
- Every workflow page should answer one concrete task, show the expected result, give numbered steps, and end with **If something goes wrong**.
- Verify links and formatting locally before committing:
  ```bash
  make docs-build   # runs mkdocs build --strict
  make docs-serve   # live preview at http://127.0.0.1:4400/
  ```
- Regenerate screenshots/GIFs using real open datasets (F3 Netherlands / Volve) + synthetic 4D via `./scripts/generate-docs-media.sh` (keep GIFs ≤ 3 MB and PNGs ≤ 600 KB, with clean folder paths in the status bar).
