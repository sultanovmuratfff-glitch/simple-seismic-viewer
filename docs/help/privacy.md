# Privacy & data security

Seismic data is often proprietary and confidential. Simple Seismic Viewer is designed to keep your data safe and under your control.

## Read-only access to your seismic data

- **Your original files are never modified.** Simple Seismic Viewer opens local, SSH, S3, GCS, and HTTP datasets strictly for reading.
- Any display changes — colormaps, clipping, AGC, bandpass filters, derived Difference/Norm volumes, and even **Apply Header Changes** in *Headers / Structure* — live only in memory during your session and are never written back to your `.sgy`, Zarr, or MDIO files.

## No telemetry, no cloud middlemen

- Simple Seismic Viewer has **zero analytics, zero telemetry, and zero background phone-home**.
- All remote connections (SSH/SFTP, S3, Yandex Cloud, GCS, HTTPS) go **directly** from your machine to your cluster or storage bucket — nothing is proxied through any third-party service.

## How credentials are stored

- **SSH:** Uses your standard system `ssh` client, `~/.ssh/config`, and `ssh-agent`. Simple Seismic Viewer never copies or stores your SSH private keys.
- **S3 / Yandex Cloud / GCS:** Connection metadata (bucket URI, region, endpoint, profile name) is saved in `profiles.json`. **Secret keys and tokens are never written to plaintext files** — they are stored in your operating system's native secret store:
  - **macOS:** macOS Keychain
  - **Windows:** Windows Credential Manager
  - **Linux:** Secret Service (GNOME Keyring / KWallet)

## What is stored in the local cache

- **Disk cache** holds geometry indices (`.idx`) and recently read remote chunks so revisiting slices is instant.
- If you work on a shared workstation or need to remove cached chunks from a confidential survey, open **Tools → Cache & Storage...** and click **Clear Disk Cache** (or delete the cache directory listed in [Settings](../reference/settings.md)).
