<p align="center">
  <img src="assets/logo-badge.png" alt="Simple Seismic Viewer logo" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Open, explore, and compare <strong>2D, 3D, and 4D seismic surveys</strong> in seconds — on your laptop, your HPC cluster, or cloud storage.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Releases" /></a>
  <a href="docs/index.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="Documentation" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Platforms" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Simple Seismic Viewer 3D Seismic Exploration" width="920" />
</p>

## Why Simple Seismic Viewer

Checking a seismic cube shouldn't mean:

- **Copying terabytes off the cluster** just to inspect a few inlines or check header geometry.
- **Fighting laggy VNC / X11 sessions** over a VPN to look at a migration test.
- **Launching a heavy interpretation suite** (or writing a one-off Python script) just to compare two processing runs.

Simple Seismic Viewer is a single lightweight desktop app that opens 100 GB+ surveys instantly — reading only the slices you are looking at, without modifying your original files.

## Highlights

- **Open massive surveys immediately:** Browse **SEG-Y**, **Zarr**, and **MDIO** folders right away. Automatic Big/Little-endian detection and one-click geometry byte auto-detection handle non-standard SEG-Y deliveries cleanly.
- **Work directly on HPC clusters & cloud storage:** Connect over **SSH** (using your normal `~/.ssh/config`, bastion hosts, and 2FA) or open **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage**, and **HTTPS** buckets with OS Keychain credential storage.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Remote Connections Hub" width="880" />
</p>

- **Compare two processing runs:** Link side-by-side viewports, blend layers with a draggable **Swipe Curtain**, **Wiggle over Color**, **Alpha**, or **Checkerboard**, or compute instant **Difference (`A − B`)** and **Norm** volumes on the fly.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Side-by-side Linked Comparison Workspace" width="880" />
</p>

- **Watch 4D evolution & live cluster jobs:** Turn a sequence of 3D cubes (FWI velocity updates, RTM iterations, or 4D vintages) into a smooth **4D Animation** with a locked color scale and **Live** folder watching.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="60-Iteration 4D Seismic Animation in 3D Cutaway View" width="880" />
</p>

- **Fast seismic QC & header inspection:** Click any trace for its **1D waveform**, **FFT spectrum**, **AGC**, and **Ormsby bandpass** filter; measure distances and travel times with the **Ruler**; inspect EBCDIC/Binary/Trace headers and tune **Geometry & Byte Order** with a live preview.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Headers and Geometry Inspector" width="880" />
</p>

- **15 persistent workspaces per folder:** Organize custom `N × M` grids saved automatically for every local or remote project folder.

## Try it in 5 minutes

1. **Download** the package for **macOS** (`.dmg`), **Windows** (`.zip`), or **Linux** (`.tar.gz`) from [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — see [Install](docs/get-started/install.md).
2. **Open a project folder:** Press `Cmd+O` / `Ctrl+O` for a local folder, `Cmd+Shift+O` / `Ctrl+Shift+O` for an SSH cluster or cloud bucket, or drag a folder onto the window.
3. **Drag a survey into a viewport** and step through Inlines, Crosslines, Time Slices, or switch to **3D**.

Follow the step-by-step [Your first survey in 5 minutes](docs/get-started/first-survey.md) walkthrough.

## Works with

- **Seismic formats:** SEG-Y (Big & Little-endian, custom header bytes), Zarr, and MDIO — [details](docs/reference/formats-segy.md)
- **Local & shared storage:** laptop drives, external SSDs, Lustre / NFS
- **Remote clusters:** direct SSH / SFTP — [guide](docs/workflows/hpc-cluster.md)
- **Cloud storage:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [guide](docs/workflows/cloud-storage.md)

## Documentation

- [Get started](docs/get-started/install.md) — Install, 5-minute walkthrough, and interface tour
- [Workflows](docs/workflows/segy-geometry.md) — Fixing SEG-Y header bytes, HPC SSH, Cloud, Compare runs, 4D Live, Trace QC
- [Reference](docs/reference/formats-segy.md) — Formats, SEG-Y bytes, Settings, Keyboard & trackpad shortcuts, Glossary
- [Help](docs/help/troubleshooting.md) — Troubleshooting & FAQ, Privacy & data security

Preview the full documentation site locally on port `4400`:

```bash
make docs-serve
# or: ./scripts/serve-docs.sh
```

## For developers

Built in Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). See [Architecture](docs/developers/architecture.md), [Build from source](docs/developers/build-from-source.md), and [Contributing](CONTRIBUTING.md).

## Data credits & License

- Open seismic datasets referenced in tutorials and showcases: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) and **Volve** (Equinor and former Volve license partners, Equinor Open Data Licence).
## Portable Projects & MCP Server

- **Portable project file (`.ssv-project.json`)**: place a `.ssv-project.json` in any SEG-Y folder to automatically restore named workspaces, window titles/comments, shared clip groups, blend modes, 4D series, and persisted virtual diffs (`A - B`, `|A - B|`, L1/L2/RMS) on open.
- **Window titles & comments**: right-click any window header → **Add title and comment** (with hover tooltip for comments).
- **CLI flags**:
  - `simple-seismic-viewer --open <folder>` — open a folder (and its `.ssv-project.json`) on startup.
  - `simple-seismic-viewer --automation <script.json>` — run headless automation scripts (alias for `--test-script`).
- **Python MCP server (`mcp/`)**: install with `pip install -e ./mcp` to expose `ssv-mcp` tools (`ssv_inspect_folder`, `ssv_create_project`, `ssv_add_workspace`, `ssv_create_4d_series`, `ssv_add_derived_volume`, `ssv_validate_project`, `ssv_render_previews`).

- Simple Seismic Viewer is licensed under the [MIT License](LICENSE).
