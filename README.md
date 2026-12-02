# ViscopuppyViewer

A fast, cross-platform 2D/3D/4D SEG-Y seismic data viewer built in Rust with `egui` and `eframe`.

> Built with **Craft Anything**.

## Download & Installation

Pre-built binaries and installers are published on the repository **Releases** page:
- **macOS** (`arm64`, `x86_64`, `universal`): `.dmg` disk image or `.tar.gz` bundle (`ViscopuppyViewer.app`)
- **Linux** (`x86_64`, `aarch64`): release archive
- **Windows** (`x86_64`): release zip

Or build and run directly from source (requires Rust toolchain):

```bash
cargo run --release
```

## Features

- **2D & 3D SEG-Y Visualization**: Interactive **Inline**, **Crossline**, **Z Slice**, and arbitrary cut planes in 2D sections and rotatable 3D cubes (`3D` toggle per window).
- **Per-Object Display Controls**: Independently toggle `Color`, `Wiggle`, `Rev` (reversed polarity), `Gain`, `AGC`, and select among 9 colormaps (`Red-White-Blue`, `Blue-White-Red`, `Grayscale`, `Seismic Classic`, `Turbo`, `Jet`, `Viridis`, `Inferno`, `Plasma`) per layer in `Window Objects`.
- **Percentile Auto-Clip & Physical Colorbar**: Configure continuous `Sym %`, `Asym %`, or `Manual` `[min, max]` clipping ranges per object to handle strong amplitudes or FWI/RTM gradients cleanly.
- **Multi-Layer 2D Blending**: Overlay two layers (`A` and `B`) in the same viewport using `Alpha`, `Wiggle over Color`, draggable `Swipe Curtain`, `Checkerboard`, or `Interleaved` trace blocks.
- **1:1 True Aspect Ratio & Operations Bar**: Lock 1:1 geometry in both 2D and 3D views, toggle Colorbar, Z-Lines, and Header Plots directly from each window's header bar.
- **4D Animation Builder & Live Watch (`Tools → 4D Animation...`)**: Assemble custom 4D animations from any open 2D/3D SEG-Y files in arbitrary order, scrub frames, control `FPS`/`Loop`, lock clip across frames (`Clip Locked`), and monitor watched folders (`Live`).
- **Difference & Per-Trace Norm (`Tools → Difference / Norm...`)**: Create temporary `Raw (A - B)`, `Abs |A - B|`, `Trace L1`, `Trace L2`, and `Per-Trace RMS` volumes from loaded objects.
- **15 Per-Folder Workspaces**: Unlimited resizable `N×M` multi-window grid with linked viewport synchronization (`Link`), per-folder persistent layouts, and strict configuration integrity checking.
- **1D Trace & Header Inspector**: Click any 2D trace to inspect its 1D waveform, RMS AGC, bandpass filter, and FFT amplitude/phase spectrum; browse EBCDIC, Binary, and per-trace SEG-Y headers in the `Headers` tab.

## How to Use

1. **Open Data**:
   - Drag and drop `.sgy`/`.segy` files from your file manager directly into any viewport window, use **File → Open SEG-Y...** (`Cmd+O`), or open a project directory via **File → Open Folder...**.
   - Switching folders automatically clears previous objects and loads that folder's saved 15 workspaces.
2. **Arrange Workspaces**:
   - Select Workspace `1..15` on the left icon rail.
   - Set the `Layout: N × M` grid, drag pane borders or corner grips to resize windows freely, and drag objects from `Project Objects` onto any window.
3. **Inspect & Blend**:
   - In a window's `Window Objects` subpanel, toggle `Color`/`Wiggle`/`Rev`, pick a colormap, adjust `Sym %` / `Asym %` / `Manual` clip, and choose a `Layer Blend` mode when viewing multiple visible layers.
   - Use **Link** in multiple windows to synchronize pan, zoom, slice position, 3D camera, and 4D frame index.
4. **Create a 4D Animation**:
   - Open **Tools → 4D Animation...**, pick files from `Open Files` (`+`, `Add All`, or `Add Sorted (A-Z)`), arrange frame order (`↑`/`↓`), name the animation, and click **Create 4D Animation**.
   - Play, pause, or scrub frames using the bottom bar; enable **Live** to follow new/updated SEG-Y files in an opened folder.
5. **Shortcuts & Trackpad Gestures**:
   - `Two-finger drag / scroll`: Orbit 3D Cube or Pan 2D Section
   - `Two-finger pinch`: Smooth Zoom
   - `Shift + two-finger scroll`: Move Arbitrary Cut Plane
   - `Click trace in 2D`: Open 1D waveform + FFT window
   - `Cmd+O`: Open SEG-Y | `Cmd+E`: Export PNG | `Cmd+\` or `Shift+F11`: Toggle Project Objects

## License

Licensed under the [MIT License](LICENSE).
