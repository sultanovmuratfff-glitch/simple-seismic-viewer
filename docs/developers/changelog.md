# Changelog

All notable user-facing changes, releases, and fixes are tracked in [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## Recent highlights (Unreleased)

- **Smart SEG-Y Reading:** Automatic Big-endian / Little-endian detection, full Rev 1 & Rev 2 sample format decoding, Extended Textual File Headers, configurable header byte locations with live preview, one-click geometry auto-detection banner, and per-file / per-folder persistence.
- **UI/UX Modernization & Rebranding:** Rebranded to **Simple Seismic Viewer** with unified Phosphor icon system, custom Stratified Subsurface Slice app icon, clean empty states, and single-row MkDocs Material documentation.
- **HPC SSH/SFTP & Cloud Storage:** Unified VS Code-style Remote Connections hub with `~/.ssh/config` (`ProxyJump`, `ControlMaster`, 2FA), S3 / Yandex Cloud / GCS / HTTPS, OS Keychain secret storage, and Zarr v2/v3 + MDIO v0/v1 (including ZFP) streaming.
- **4D Animation & Multi-Layer Blending:** 4D iteration scrubber with **Live** folder watch, Swipe Curtain / Wiggle over Color / Checkerboard / Alpha blending, and on-the-fly Difference / Norm volumes.
