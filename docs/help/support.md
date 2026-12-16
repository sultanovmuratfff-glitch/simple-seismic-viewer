# Get help & report a bug

Found a bug, a SEG-Y file that does not open as expected, or a feature you would love to see? Open an issue on the [Issue Tracker](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues).

## What to include in a bug report

The more context you provide, the faster we can reproduce and fix the issue:

1. **Operating system & version** (for example macOS 15 Apple Silicon, Windows 11, Ubuntu 24.04).
2. **Dataset format & approximate size** (SEG-Y / Zarr / MDIO, e.g. `12 GB SEG-Y, 3D`).
3. **Where the data lives** (Local SSD, Lustre/NFS, SSH/SFTP, S3, Yandex Cloud, GCS, or HTTPS).
4. **Header details (for SEG-Y issues):** A screenshot of the **Headers / Structure** view (showing the Binary Header, **Geometry & Byte Order**, and first few rows of Trace Headers) — without sharing proprietary seismic amplitudes.
5. **Exact steps to reproduce** and the message shown in the bottom status bar.

## Security issues

If you discover a security vulnerability (for example related to credential handling or SSH command parsing), please follow [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md).
