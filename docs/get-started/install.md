# Install Simple Seismic Viewer

Simple Seismic Viewer is distributed as a single standalone application for **macOS**, **Windows**, and **Linux** — no Python environment, no database, and no server-side installation on your cluster is required.

Download the latest release archive for your operating system from the [Releases page](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Download the `.dmg` disk image for your Mac:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Double-click the `.dmg` and drag **Simple Seismic Viewer.app** into **Applications**.
    3. Launch **Simple Seismic Viewer** from Applications or Spotlight.

    !!! note "First-launch macOS Gatekeeper notice"
        Because release builds are not yet Apple-notarized, macOS may show *"Simple Seismic Viewer cannot be opened because the developer cannot be verified"*.

        To open it once (macOS remembers your choice afterwards):

        - **Option A (Finder):** Right-click **Simple Seismic Viewer.app** in **Applications** → **Open** → click **Open** in the dialog.
        - **Option B (Terminal):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Download `SimpleSeismicViewer-<version>-windows-x86_64.zip` from **Releases**.
    2. Right-click the `.zip` file → **Extract All...** and pick any folder (for example `C:\Tools\SimpleSeismicViewer`).
    3. Double-click `simple-seismic-viewer.exe` to start.

    !!! tip "Windows SmartScreen"
        If Windows Defender SmartScreen asks for confirmation on first run, click **More info** → **Run anyway**.

=== "Linux"

    1. Download `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (or `linux-arm64.tar.gz` for ARM workstations).
    2. Extract and run:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. Optionally move the binary onto your `PATH`:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Requirements

- **Operating system:** macOS 12+, Windows 10/11 (64-bit), or any modern Linux desktop (X11 or Wayland with OpenGL 3.3+).
- **Memory:** 4 GB RAM is plenty — even for 100 GB+ surveys, because only the slices you view are loaded.
- **For HPC cluster access:** standard OpenSSH (`ssh`) installed on your machine (already built into macOS, Windows 10/11, and Linux).

## Next step

Ready to open your first cube? Follow [Your first survey in 5 minutes](first-survey.md).

!!! info "Building from source"
    If you prefer to compile the application yourself, see [Build from source](../developers/build-from-source.md).
