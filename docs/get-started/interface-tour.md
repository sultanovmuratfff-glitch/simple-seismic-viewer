# Interface tour

Simple Seismic Viewer is organized around five clean areas so you can keep multiple views, headers, and remote connections close at hand without clutter.

![Simple Seismic Viewer Workspace](../assets/2d-exploration.png)

## 1. Left icon rail

The narrow strip on the far left lets you switch contexts in one click:

- **Workspaces `1`–`15`**: Fifteen independent, color-coded workspaces remembered automatically for each project folder. Use Workspace 1 for general 3D slicing, Workspace 2 for QC comparisons, Workspace 3 for 4D animations, and so on.
- **Headers / Structure** *(table icon)*: Switch the main area to inspect SEG-Y textual/binary/trace headers, fix geometry byte locations, or browse Zarr/MDIO hierarchy and attributes.
- **Toggle Project Objects** *(sidebar icon)*: Show or hide the Project Objects sidebar (++cmd+backslash++ on macOS, ++ctrl+backslash++ on Windows/Linux, or ++shift+f11++).
- **Settings** *(gear icon at bottom)*: Open **Cache & Storage / Network I/O** settings.

## 2. Project Objects sidebar

Lists every dataset discovered in the current local or remote folder, grouped into **4D Animations**, **SEG-Y**, **Zarr / MDIO**, and **Derived** volumes:

- **Click** a dataset to select it for the **Headers / Structure** view.
- **Drag** any dataset or 4D animation onto any viewport pane to display or overlay it.
- Small badges next to a SEG-Y name indicate special reading settings (for example `LE` for Little-endian or `9/21` for custom inline/crossline bytes).
- Symbolic links inside local folders are followed automatically and marked with a link icon.

## 3. Workspace bar & grid (`Layout: N × M`)

Across the top of the workspace:

- Set any **`N × M`** grid of viewports (for example `1 × 2` for side-by-side comparison or `2 × 2` for Inline / Crossline / Time Slice / 3D).
- Drag the divider between panes to resize them, or click **Fit** to reset equal proportions.
- Toggle **Link** on individual viewports to synchronize slice indices, zoom, pan, 3D camera orientation, and 4D frame playback.

## 4. Viewport toolbar & Window Objects

Every viewport pane has its own compact header bar:

- **Window Objects** *(list icon)*: Opens the per-pane control drawer where you adjust **Gain**, **Clipping** (`Sym %`, `Asym %`, `Manual`), **Colormap**, **Color / Wiggle / Polarity**, **Layer Blending**, **Header Filters**, and **3D Cube** plane visibility.
- **Slice Axis & Stepper**: Choose **Inline**, **Crossline**, **Time Slice**, or **Arbitrary Cut**, step with `<` / `>`, and set the step increment.
- **Stretch & `1:1`**: Adjust horizontal (`W:`) and vertical (`H:`) stretch independently, click **Reset**, or lock true **`1:1`** aspect ratio.
- **Overlays**: Toggle **Colorbar**, **Z-Lines** (grid lines), **Header Plot** (offset, CDP X, elevation, etc.), and **`2D` / `3D`** mode.

## 5. Bottom status bar

- **Left — Remote pill**: Shows whether you are browsing a local folder or a remote SSH/Cloud location. Click it anytime to open **Remote Connections** (++cmd+shift+o++ / ++ctrl+shift+o++).
- **Middle — Status message**: Reports the last action or any warning (hover to read long paths or messages).
- **Right — Cache & Network indicator**: Live network throughput, active transfers, and memory/disk cache usage. Click it to open **Cache & Storage** settings.
