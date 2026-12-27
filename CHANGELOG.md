# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-27

### Added
- **Portable Project File (`.ssv-project.json`)**:
  - Added `src/project.rs` JSON schema storing named workspaces, window titles/comments, shared clip groups, blend modes, 4D series, and persisted virtual diff definitions (`raw`, `abs`, `trace_l1`, `trace_l2`, `trace_rms`).
  - Automatically loads `.ssv-project.json` when opening a folder in Simple Seismic Viewer.
- **Named Workspaces & Window Title/Comment Context Menu**:
  - Added `name` to workspace tabs (`SavedWorkspace`) and `title`, `comment`, `clip_group` to windows (`SavedWindow`).
  - Added right-click context menu on window headers to add/edit/clear a title and comment with hover tooltip display.
- **CLI Flags & Extended Automation**:
  - Added `--open <folder>` and `--automation <script.json>` CLI flags in `run_native_app`.
  - Extended `AutomationStep` with `set_blend_mode`, `set_clip_manual`, `set_show_wiggle`, `set_agc`, and `set_window_title`.
- **Python MCP Server (`mcp/`)**:
  - Added installable `simple-seismic-viewer-mcp` package (`pip install -e ./mcp` → `ssv-mcp`) with tools to inspect SEG-Y folders, create/validate `.ssv-project.json`, manage workspaces/4D series/virtual diffs, and render preview screenshots.

### Added (earlier)
- **Multi-Language Localization (9 Languages: UI, README & MkDocs)**:
  - Added full UI localization (`src/i18n/`) supporting **English**, **Russian (`Русский`)**, **Interslavic Cyrillic (`Меджусловјанскы`)**, **Simplified Chinese (`简体中文`)**, **Japanese (`日本語`)**, **Spanish (`Español`)**, **Brazilian Portuguese (`Português (BR)`)**, **French (`Français`)**, and **Indonesian (`Bahasa Indonesia`)** across menus (including native macOS `muda` menu bar), sidebars, viewport controls, 1D trace/spectrum windows, SEG-Y headers/geometry/filters, Remote Command Palette, and Cache & Storage settings.
  - Embedded SIL OFL `NotoSans-Regular.ttf` (Latin + Extended Cyrillic `ј, љ, њ, є`), `NotoSansSC-Regular.otf` (Simplified Chinese CJK), and `NotoSansJP-Regular.otf` (Japanese CJK) into the binary for reliable cross-platform glyph rendering.
  - Added 1-click language switchers in the bottom status bar, **View → Language**, and **Tools → Cache & Storage...**, persisted in `config_v2.txt` (`LANG|...`), with locale-aware **Help → Documentation** links.
  - Added translated READMEs (`README.ru.md`, `README.isv.md`, `README.zh-CN.md`, `README.ja.md`, `README.es.md`, `README.pt-BR.md`, `README.fr.md`, `README.id.md`) with cross-language links across all 9 READMEs.
  - Configured `mkdocs-static-i18n` in `mkdocs.yml` and `docs/overrides/partials/header.html` with a header language switcher and translated all 24 MkDocs documentation pages into all 8 non-English locales (`ru`, `cu`, `zh`, `ja`, `es`, `pt`, `fr`, `id`).
- **Smart SEG-Y Reading: Custom Header Byte Mapping, Auto-Detection & Little-Endian Support (Issue #22)**:
  - Automatic Big-endian / Little-endian detection (SEG-Y rev2 marker `0x01020304`/`0x04030201` + binary header, file-size, and first-trace heuristics) with manual `Auto` / `Big-endian` / `Little-endian` override.
  - Full big- and little-endian sample decoding across SEG-Y rev1/rev2 formats: IBM 32-bit float (1), signed/unsigned 8/16/32/64-bit integers (2, 3, 8, 9, 10, 11, 12, 16), and IEEE float32/float64 (5, 6), plus Extended Textual File Headers (bytes 3505–3506).
  - Configurable 1-based header byte locations (`int32` / `int16`) for Inline, Crossline, CDP X, CDP Y, and Coordinate Scalar, with isolated `.idx` cache keys per mapping/endianness (existing standard BE `.idx` caches remain valid).
  - Automatic geometry byte detection with a one-click banner (**Use these** / **Details...** / **Keep as is**) when standard bytes `189 / 193` do not yield a 3D grid, plus a **Geometry & Byte Order** panel in *Headers / Structure* with live trace preview and `Standard (189 / 193)` reset.
  - Per-file and per-folder SEG-Y read settings persisted in `config_v2.txt` (priority: file → folder → auto) with compact `LE` / custom-byte badges in *Project Objects*.
- **Geophysicist-Oriented MkDocs Material Documentation Site, Showcase Media & README Refresh (Issue #22, Issue #15)**:
  - Migrated documentation from `mdBook` to **MkDocs Material** (`mkdocs.yml`, light theme, single-row header with inline tabs, OS-synced tabs, Mermaid diagrams, glightbox zoom, `make docs-serve` on port `4400`, and GitHub Pages workflow `.github/workflows/docs.yml`).
  - Rewrote all 23 documentation pages using a task-oriented Diátaxis structure (*Get started*, *Workflows*, *Reference*, *Help*, *For developers*), covering SEG-Y geometry & byte locations, HPC SSH/bastion recipes, cloud storage with read-only IAM policies, processing-run comparison, 4D live watch, trace QC, Troubleshooting/FAQ, Privacy & security, and Architecture.
  - Added `scripts/fetch-demo-data.sh` for open datasets (F3 Netherlands / Volve) and updated `scripts/generate-docs-media.sh` with clean folder paths, `--skip-4d`, and the new `compare-runs.png` showcase screenshot.
  - Refreshed `README.md` and `.github/ISSUE_TEMPLATE/bug_report.yml` for practicing geophysicists, and updated `DOCS_URL` (`Help → Documentation`) to `docs/index.md`.
- **Out-of-Core Core Engine, Local mmap/pread, LRU Cache & Lazy Derived Volumes (Issue #7)**:
  - Unified `ByteStore` (`LocalMmapStore` + Lustre/NFS-friendly coalesced `LocalPreadStore`) and `VolumeSource` engine with non-blocking `tokio` `SliceScheduler` and per-slot request cancellation.
  - Two-tier `CacheManager`: byte-budgeted RAM LRU cache for decoded slices and Disk LRU cache (`~/.cache/viscopuppy`) for `.idx` geometry indices and chunks, configurable via **Tools → Cache & Storage...** and the clickable bottom status bar cache indicator.
  - `SegyOutOfCoreSource` with O(1) regular-grid probing (Inline-major & Crossline-major), sampled amplitude statistics, and compact `VPIDX001` `.idx` indexing (automatic or background with progress & cancellation) for irregular surveys.
  - Migrated 2D sections, 3D Cube (`Cube3DSlices`), paged `Headers` tab with on-demand trace loading, and per-slice Bandpass/AGC onto the out-of-core engine.
  - Virtual `LazyDerivedSource` for `Difference / Norm` (`Raw A-B`, `Abs |A-B|`, `Per-Trace L1`, `Per-Trace L2`, `Per-Trace RMS`) computed on-the-fly per slice with flat memory usage.
- **Cloud Backends (S3 / Yandex Cloud / GCS / HTTP), Zarr/MDIO (with ZFP) & Multi-Header SEG-Y Filtering (Issue #9)**:
  - Unified `object_store` cloud backends (`ObjectStoreByteStore`, `CachedObjectStore`, `NetworkTelemetry`) supporting S3 / Yandex Object Storage / S3-compatible servers (with automatic path-style for IP/localhost endpoints and virtual-hosted domain rewriting), native Google Cloud Storage (`gs://`, including custom emulator base URLs), and direct HTTP(S) datasets.
  - Out-of-core Zarr v2/v3 and MDIO v0/v1 reader (`ZarrMdioSource`) with Blosc/Zstd/Gzip/ZFP compression, `statsV1`-first parallel metadata opening, 48-way cancellable chunk streaming, and chunk-strided progressive preview across all 2D and 3D axes.
  - Folder-only auto-discovery (including local symlinks for SEG-Y and Zarr/MDIO directories) via dedicated `File → Open Local / S3 / GCS / HTTP(S) Folder...` dialogs with categorized `Project Objects` and a type-aware `Headers / Structure` inspector.
  - Multi-header SEG-Y dimension filtering (e.g. `Offset (37)` / `TR_OFF`, custom headers, range & `MeanStack`) directly inside per-object `Window Objects` settings, plus flicker-free 3D slice caching.
  - Updated Linux and Windows Docker cross-build files (`cmake`, `g++`) for ZFP compilation.
- **HPC SSH/SFTP (OpenSSH), Connection Profiles, OS Keychain & VS Code-Style Remote Hub (Issue #10)**:
  - OpenSSH SFTP backend (`SftpSession`, `SftpByteStore`, `SftpObjectStore`) invoking system `ssh -s sftp` via `openssh-sftp-client` with full `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos, and 2FA support, plus safe handling of `-F` config paths containing spaces (`resolve_ssh_config_for_cli`).
  - `ZarrMdioSource::open_sftp` for streaming Zarr/MDIO cubes over SFTP and reduced 24-trace remote SEG-Y sampling for fast O(1) opens over high-latency links.
  - Connection `ProfileStore` (`profiles.json`) with OS Keychain (`keyring`) secret storage (zero plaintext secrets written to disk) and automatic fallback to `~/.ssh/config`, `~/.aws/credentials`, and GCP ADC.
  - Unified VS Code Remote-SSH style **Remote Command Palette** & bottom-left vector-icon status pill (`Remote` / `SSH:` / `S3:` / `GCS:` / `HTTP:`) with SSH command-line & `~/.ssh/config` host parser, built-in remote folder browser (`Browse Folders...`, `Browse Current Folder`, `Up`, `Refresh`), remote folder persistence across all 15 workspaces, and 4D neighbor-frame prefetching / remote Live polling.
- **Automated GUI Testing (`egui_kittest` & Scripted Real-Window E2E Runner) (Issue #12)**:
  - Extracted `viscopuppy_viewer` library crate (`src/lib.rs`, `src/app.rs`, thin `src/main.rs`) and upgraded to `eframe` / `egui_kittest` `0.30` with isolated `--config-dir` overrides.
  - Added 10 headless `egui_kittest` UI integration tests plus 2 `#[ignore]` live Docker GUI tests (`live_gui_vscode_palette_s3_and_gcs_browse_and_open` and `live_gui_vscode_palette_sftp_proxyjump_and_15gb_browse`) in `tests/gui_kittest.rs`.
  - Added `--test-script <path.json>` scripted E2E automation driver (`src/automation.rs`) and `tests/e2e_window.rs` (`e2e_real_window_script_local_and_screenshot`) for native `eframe::run_native` window verification and PNG capture.

### Changed
- **UI/UX Modernization & Unified Phosphor Icon System (Issue #21)**:
  - Integrated offline-bundled `egui-phosphor` (`0.8`, Regular) and replaced all 17 hand-coded `paint_*_icon` primitives and raw text/symbol controls with crisp HiDPI Phosphor icons.
  - Refined the Light-only palette contrast, replaced `№` with `#`, and removed the dead `28px` right edge strip.
  - Normalized all viewport header toolbar controls (`Inline`/`Crossline`/`Time Slice` combo, `<`/`>` steppers, slice index, `DragValue`, `Reset`, `1:1`, colorbar/z-lines/header-plot, `2D`/`3D`, link, overflow, close) to a uniform `22px` height.
  - Updated the Left Icon Rail (`SIDEBAR_SIMPLE` for Project Objects, bottom `GEAR` for Cache & Storage / Settings), added full Windows/Linux `View` menu parity with `Reset Saved Layout...` confirmation, truncated long Status Bar messages with hover tooltips, and prevented 4D Scrubber control clipping.
  - Added centered empty states with clickable CTAs, collapsible `Display & Scale` cards in Window Objects, 2D `Ruler` toggle and `HeaderPlotField` selector, resizable column splitters + `Go to trace #` + full-row blue highlight + read-only Zarr/MDIO JSON in `Headers / Structure`, labeled `f1`–`f4` Bandpass fields in 1D Trace, adaptive `Remote Connections` palette with `↑`/`↓`+`Enter` navigation, and `Difference / Norm` dimension validation.
- **Rebranded to Simple Seismic Viewer (Issue #20)**:
  - Renamed Rust crate/binary to `simple-seismic-viewer` (`simple_seismic_viewer`), window titles, macOS `MacMenuBar`, `scripts/package-macos.sh` (`Simple Seismic Viewer.app`, `com.simpleseismicviewer.app`, `SimpleSeismicViewer-<ver>-macos-<arch>.*`), `scripts/ci-release.sh`, `docker/Dockerfile.linux`, `docker/Dockerfile.windows`, `.github/` templates, `CONTRIBUTING.md`, `AGENTS.md`, and demo SEG-Y EBCDIC headers.
  - Added Apple HIG-padded `assets/icon.png` (1024×1024 RGBA), multi-size Windows `assets/icon.ico`, and `assets/logo-badge.png` using the **Stratified Subsurface Slice** logo.
  - Migrated native config, disk cache, connection profiles, and OS Keychain service identifiers to `SimpleSeismicViewer` / `simple-seismic-viewer` with one-time automatic migration from legacy `ViscopuppyViewer` / `viscopuppy`.
  - Replaced `Help → Shortcuts & Trackpad Gestures` with `Help → Documentation` opening the configurable `DOCS_URL` in the default browser (plus `About Simple Seismic Viewer` on non-macOS).
  - Disabled `NSWindow.allowsAutomaticWindowTabbing` on macOS so AppKit no longer injects `Show Tab Bar` / `Show All Tabs` into `View`.
- Replaced separate per-provider remote dialogs and profile windows with the unified VS Code-style Remote Command Palette, and removed unused interactive **Export PNG** menu/shortcut (`--screenshot` / scripted E2E screenshot capture remains for automated tests).

### Removed
- Removed `Save Active SEG-Y...` from both macOS and Windows/Linux `File` menus, `Cmd+S` / `Ctrl+S` shortcut, and the in-app `MacBook Trackpad Gestures & Shortcuts` popup window (Issue #20).

### Fixed
- Kept remote `IrregularUnindexed` SEG-Y files O(1) lazy on open instead of auto-starting full trace-header indexing over SFTP/cloud (manual `"Build .idx"` remains available in *Cache & Diagnostics*), and restricted 5-second remote Live polling to active 4D series.

## [0.2.0] - 2026-12-02

### Added
- **Per-Object Display Controls & Unbounded Viewport Resizing (Issue #1)**:
  - Independent `Color`, `Wiggle`, `Rev` (polarity reversal), and `Colormap` controls per object inside `Window Objects`.
  - Unbounded `N×M` grid cell column/row resizing via dividers, corner grips, and `Win: W × H` inputs with workspace scrollbars.
  - Persistent 15-workspace layouts and session settings per opened folder (`VISCOPUPPY_CONFIG_V2`).
- **True Aspect Ratio 1:1 Toggle (Issue #2)**:
  - Synchronized `1:1` aspect ratio toggle in both 2D sections and 3D cube viewports with locked X/Y zoom scaling.
- **Sequential Colormaps, Colorbar, Asymmetric Clip & Header Operations Bar (Issue #3)**:
  - Sequential colormaps: `Turbo`, `Jet`, `Viridis`, `Inferno`, `Plasma` alongside seismic diverging palettes (`Red-White-Blue`, `Blue-White-Red`, `Grayscale`, `Seismic Classic`).
  - Vertical colorbar with symmetric or asymmetric `[min, max]` display range (`Sym %`, `Asym %`, `Manual`), available and toggleable in both 2D sections and 3D cube viewports.
  - Per-object continuous percentile auto-clip slider for handling FWI gradients and RTM amplitude singularities.
  - Compact Operations icon strip (`1:1`, `Colorbar`, `Z-Lines`, `Header Plot`) in the window header bar with automatic overflow dropdown menu (`Ops` / `...`).
- **Multi-Layer 2D Blending Modes (Issue #4)**:
  - Blend Layer A and Layer B inside a single viewport with `Alpha`, `Wiggle over Color`, `Swipe Curtain` (interactive draggable vertical/horizontal split), `Checkerboard`, and `Interleaved` trace blocks.
  - Explicit `A:` / `B:` layer selectors and swap button in `Window Objects` for managing windows with many loaded layers.
- **Custom 4D Animation Builder, Scrubber & Live Watch (Issue #5)**:
  - Cleanly separated **New 4D Animation** (`Tools → 4D Animation...`) and **Edit 4D Animation** (gear button per animation in `Project Objects`) resizable windows with file search filter, dual horizontal/vertical scroll panes, fixed-width `#` frame indices, paired Up/Down reorder arrows, `Add All`, `Add Sorted (A-Z)`, `Sort A-Z`, `Reverse`, and manual drag-and-drop placement onto any viewport.
  - Bottom **4D Scrubber Bar** with `Play/Pause`, step `<`/`>`, frame slider, `FPS`, `Loop`, `Live` Watch (automatic folder mtime refresh), `Clip Locked` across frames, and linked-window 4D synchronization.
- **Strict Configuration Integrity Protection**:
  - Strict validation on startup and when switching folders; corrupted `config_v2.txt` or invalid folder workspace entries trigger a **Config Integrity Warning** dialog and initialize a clean default workspace instead of silently misbehaving.

### Changed
- Renamed user-facing **Time** labels (`Time`, `Time (ms)`, `Time Slice`, `Timelines`, `T=`) to **Z** (`Z`, `Z Slice`, `Z-Lines`, `dZ`, `Z=`) across 2D sections, 3D cubes, 1D trace viewer, header sample table, and status bars.
- Switching folders via **File → Open Folder...** clears all previously loaded `Project Objects` and switches all 15 `Workspaces` to the opened folder's own configuration.
- Replaced Unicode icon glyphs with pure vector icons (gear, warning, close, plus, and paired Up/Down reorder arrows rendered consistently on every row).
- Removed demo loading options from the **File** menu and **Project Objects** sidebar, and removed dark theme settings in favor of a unified light theme.

### Fixed & Performance
- Replaced `O(N · window)` RMS AGC with an `O(N)` sliding prefix-sum variance pass to eliminate frame drops when AGC is toggled.
- Batched 2D wiggle fills and trace strokes into unified `egui::Mesh` and batched `Shape` buffers for responsive interactive scrolling even in `Wiggle over Color` mode.

## [0.1.0] - 2026-12-01

### Added
- Cross-platform 2D/3D SEG-Y seismic viewer built with Rust and `eframe`/`egui`.
- Interactive inline, crossline, and time/depth slicing with wiggle, color, and grayscale views.
- Seismic DSP tools including RMS AGC, Gaussian-weighted AGC, bandpass filtering, and trace FFT spectrum analysis.
- Cross-platform Docker and native macOS release packaging pipeline.
