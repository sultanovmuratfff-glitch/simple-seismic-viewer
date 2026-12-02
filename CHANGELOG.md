# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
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
