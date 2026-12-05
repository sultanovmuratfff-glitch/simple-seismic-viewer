# Arsitektur: cara data besar tetap cepat

Simple Seismic Viewer ditulis dalam Rust (`edition = 2021`) menggunakan `eframe` / `egui` untuk rendering mode langsung (immediate-mode) dan `tokio` untuk I/O latar belakang non-pemblokiran. Setiap dataset — baik kubus lokal 50 MB maupun survei 200 GB di Lustre atau S3 — mengalir melalui pipeline out-of-core yang sama.

## Aliran data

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

    subgraph Sched["Penjadwalan Asinkron & Cache Dua Tingkat"]
        Q["SliceScheduler\n(per-slot CancelToken)"]
        R["Cache LRU RAM\n(Slice2D terdekode)"]
        D["Cache LRU Disk\n(indeks .idx + chunk jarak jauh)"]
    end

    subgraph UI["UI Immediate-Mode egui"]
        V2["Viewport 2D + Trace 1D / FFT"]
        V3["Kubus 3D & Potongan"]
        HD["Header / Struktur + Pratinjau Langsung"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Pilihan desain inti

### 1. `ByteStore` terpadu & pembacaan rentang tergabung
Semua I/O SEG-Y melewati trait `ByteStore` (`src/storage.rs`):
- **`LocalMmapStore`**: Akses memory-mapped zero-copy untuk SSD lokal.
- **`LocalPreadStore`**: `pread` posisional dengan penggabungan rentang otomatis (`read_ranges_coalesced`, menggabungkan celah berdekatan hingga 64 KB menjadi rentang ≤ 4 MB) untuk Lustre/NFS di mana badai page-fault `mmap` menurunkan throughput.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Dibangun di atas Apache `object_store` dengan dukungan S3/Yandex/MinIO, GCS, dan HTTP(S) beserta `NetworkTelemetry` langsung.
- **`SftpByteStore`** (`src/sftp.rs`): Memanggil biner `ssh -s sftp` sistem pengguna melalui `openssh-sftp-client`, mewarisi `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos, dan 2FA tanpa mengimplementasikan ulang SSH.

### 2. Mesin SEG-Y out-of-core (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Deteksi endianness & rev2:** Memeriksa konstanta SEG-Y rev2 (`0x01020304`/`0x04030201` pada offset biner 96..100), lalu menilai bidang header biner, keterbagian ukuran berkas (dengan Extended Textual File Headers di byte 3505–3506), dan konsistensi trace pertama.
- **Probe grid reguler O(1):** Melakukan pencarian biner pada transisi inline/crossline pertama dan memverifikasi ~28 titik probe terdistribusi di seluruh kubus sebelum mendeklarasikan `RegularInlineMajor` atau `RegularXlineMajor`.
- **Penemuan byte header otomatis:** Saat standar `189 / 193` tidak menghasilkan grid 3D, `detect_geometry_bytes` memindai kombinasi ringkas header trace berurutan + berjarak untuk menilai kandidat pasangan `(inline, crossline)` sambil menduplikasi-hapus alias sub-irisan `int32`/`int16` dan memberi penalti pada offset koordinat UTM.
- **Cache `.idx` ringkas (`VPIDX001`):** Survei tidak reguler menyimpan tabel pencarian `(inline, crossline) -> trace_idx` di disk, dikunci oleh `(uri, file_len, mtime, endian + mapping tag)` sehingga pemetaan byte kustom tidak pernah bertabrakan dengan indeks standar.

### 3. Zarr & MDIO cloud-native (`src/zarr_ooc.rs`)
- Dibangun di atas `zarrs` + `zarrs_object_store` dengan codec Blosc, Zstd, Gzip, dan ZFP.
- Pembukaan metadata `statsV1`-pertama menghindari pemindaian chunk saat dibuka.
- Streaming chunk paralel 48-arah dengan pratinjau progresif berjarak chunk melintasi sumbu Inline, Crossline, dan Irisan Waktu.

### 4. `SliceScheduler` non-pemblokiran & cache LRU dua tingkat (`src/cache.rs`)
- Setiap slot viewport `(win_id, vol_id, plane_tag)` melacak `CancelToken`. Menggeser ke irisan baru segera membatalkan permintaan usang yang sedang berjalan agar UI tetap pada 60 FPS bahkan melalui koneksi berlatensi tinggi.
- Buffer `Slice2D` yang telah didekode berada di cache LRU RAM dengan anggaran byte; chunk jarak jauh dan indeks `.idx` bertahan di cache LRU Disk yang dibatasi.

### 5. Keamanan & integrasi OS
- Rahasia disimpan melalui `keyring` (macOS Keychain, Windows Credential Manager, Linux Secret Service).
- Bilah menu macOS asli (`muda`) dan `NSWindow.allowsAutomaticWindowTabbing = false` melalui `objc2-app-kit`.
