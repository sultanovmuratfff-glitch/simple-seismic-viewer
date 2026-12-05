# Architecture: how big data stays fast

Simple Seismic Viewer is written in Rust (`edition = 2021`) using `eframe` / `egui` for immediate-mode rendering and `tokio` for non-blocking background I/O. Every dataset — whether a 50 MB local cube or a 200 GB survey on Lustre or S3 — flows through the same out-of-core pipeline.

## Data flow

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + byte mapping + O(1) probe / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Async Scheduling & Two-Tier Cache"]
        Q["SliceScheduler\n(per-slot CancelToken)"]
        R["RAM LRU Cache\n(decoded Slice2D)"]
        D["Disk LRU Cache\n(.idx indices + remote chunks)"]
    end

    subgraph UI["egui Immediate-Mode UI"]
        V2["2D Viewport + 1D Trace / FFT"]
        V3["3D Cube & Cutaway"]
        HD["Headers / Structure + Live Preview"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Core design choices

### 1. Unified `ByteStore` & coalesced range reads
All SEG-Y I/O goes through the `ByteStore` trait (`src/storage.rs`):
- **`LocalMmapStore`**: Zero-copy memory-mapped access for local SSDs.
- **`LocalPreadStore`**: Positional `pread` with automatic range coalescing (`read_ranges_coalesced`, merging nearby gaps up to 64 KB into ≤ 4 MB spans) for Lustre/NFS where `mmap` page-fault storms hurt throughput.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Built on Apache `object_store` with S3/Yandex/MinIO, GCS, and HTTP(S) support plus live `NetworkTelemetry`.
- **`SftpByteStore`** (`src/sftp.rs`): Invokes the user's system `ssh -s sftp` binary via `openssh-sftp-client`, inheriting `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos, and 2FA without re-implementing SSH.

### 2. Out-of-core SEG-Y engine (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Endianness & rev2 detection:** Checks SEG-Y rev2 constant (`0x01020304`/`0x04030201` at binary offset 96..100), then scores binary header fields, file-size divisibility (with Extended Textual File Headers at bytes 3505–3506), and first-trace consistency.
- **O(1) regular-grid probing:** Binary-searches the first inline/crossline transition and verifies ~28 distributed probe points across the cube before declaring `RegularInlineMajor` or `RegularXlineMajor`.
- **Automatic header byte discovery:** When standard `189 / 193` does not yield a 3D grid, `detect_geometry_bytes` scans a compact mix of consecutive + strided trace headers to score candidate `(inline, crossline)` pairs while deduplicating `int32`/`int16` sub-slice aliases and penalizing UTM coordinate offsets.
- **Compact `.idx` cache (`VPIDX001`):** Irregular surveys cache their `(inline, crossline) -> trace_idx` lookup table on disk, keyed by `(uri, file_len, mtime, endian + mapping tag)` so custom byte mappings never collide with standard indices.

### 3. Cloud-native Zarr & MDIO (`src/zarr_ooc.rs`)
- Built on `zarrs` + `zarrs_object_store` with Blosc, Zstd, Gzip, and ZFP codecs.
- `statsV1`-first metadata opening avoids scanning chunks on open.
- 48-way parallel chunk streaming with chunk-strided progressive preview across Inline, Crossline, and Time Slice axes.

### 4. Non-blocking `SliceScheduler` & two-tier LRU cache (`src/cache.rs`)
- Each viewport slot `(win_id, vol_id, plane_tag)` tracks a `CancelToken`. Scrubbing to a new slice cancels stale in-flight requests immediately so the UI stays at 60 FPS even over high-latency links.
- Decoded `Slice2D` buffers live in a byte-budgeted RAM LRU cache; remote chunks and `.idx` indices persist in a bounded Disk LRU cache.

### 5. Security & OS integration
- Secrets are stored via `keyring` (macOS Keychain, Windows Credential Manager, Linux Secret Service).
- Native macOS menu bar (`muda`) and `NSWindow.allowsAutomaticWindowTabbing = false` via `objc2-app-kit`.
