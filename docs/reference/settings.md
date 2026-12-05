# Settings: cache, storage, and network

Open **Cache & Storage** from the gear icon at the bottom of the left rail, via **Tools → Cache & Storage...**, or by clicking the cache readout in the bottom-right corner of the status bar.

## Memory & disk cache

Recently viewed slices are kept in memory and on disk so stepping back or re-opening a survey is instant and avoids redundant network transfers.

| Setting | Default | Range | What it controls |
| :--- | :---: | :---: | :--- |
| **RAM Cache Budget** | `1 GB` | `64 MB – 8 GB` | Memory reserved for recently viewed 2D slices. Increase if you scrub across large 4D series or many linked windows. |
| **Disk Cache Budget** | `10 GB` | `up to 100 GB` | Local disk space used for irregular-survey geometry indices (`.idx`) and cached remote chunks. |
| **Clear RAM / Disk Cache** | — | — | Frees cached slices and indices immediately without touching your seismic files. |

## Local storage access mode

Under **Local I/O Backend**, you can choose how local files are read:

- **`Auto`** *(recommended)* — Automatically chooses fast direct memory access on local SSDs and network-friendly chunked reads on shared cluster drives (Lustre / NFS).
- **`Mmap`** — Best for fast local NVMe / SSD drives.
- **`Pread`** — Switch to this mode if browsing feels sluggish on a shared network drive (Lustre, GPFS, or NFS).

## Geometry index management (`.idx`)

For large irregular SEG-Y surveys (more than 50,000 traces with missing bins or non-rectangular geometry), the **Cache & Storage** window lists each loaded volume alongside its geometry status:

- Click **Build .idx** to scan trace headers once and save a compact geometry index in your local disk cache.
- You can monitor progress and cancel indexing at any time without freezing the interface.
- Once built, reopening the same survey (even over SSH or S3) uses the cached index immediately.

## Where settings and cache files are stored

=== "macOS"

    - **Workspaces & SEG-Y header settings:** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **Saved remote profiles (non-secret metadata):** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **Secrets (S3/GCS keys):** macOS **Keychain**
    - **Disk cache & `.idx` indices:** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **Workspaces & SEG-Y header settings:** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **Saved remote profiles (non-secret metadata):** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **Secrets (S3/GCS keys):** **Windows Credential Manager**
    - **Disk cache & `.idx` indices:** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **Workspaces & SEG-Y header settings:** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **Saved remote profiles (non-secret metadata):** `~/.config/SimpleSeismicViewer/profiles.json`
    - **Secrets (S3/GCS keys):** **Linux Secret Service** (GNOME Keyring / KWallet)
    - **Disk cache & `.idx` indices:** `~/.cache/SimpleSeismicViewer/`
