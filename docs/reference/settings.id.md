# Pengaturan: cache, penyimpanan, dan jaringan

Buka **Cache & Penyimpanan** dari ikon roda gigi di bagian bawah rel kiri, melalui **Alat → Cache & Penyimpanan...**, atau dengan mengklik pembacaan cache di sudut kanan bawah bilah status.

## Cache memori & disk

Irisan yang baru dilihat disimpan di memori dan di disk sehingga melangkah mundur atau membuka ulang survei berlangsung instan dan menghindari transfer jaringan yang berulang.

| Pengaturan | Bawaan | Rentang | Yang dikendalikan |
| :--- | :---: | :---: | :--- |
| **Batas Cache RAM (RAM Cache Budget)** | `1 GB` | `64 MB – 8 GB` | Memori yang dicadangkan untuk irisan 2D yang baru dilihat. Tingkatkan jika Anda menggeser rangkaian 4D besar atau banyak jendela tertaut. |
| **Batas Cache Disk (Disk Cache Budget)** | `10 GB` | `hingga 100 GB` | Ruang disk lokal yang digunakan untuk indeks geometri survei tidak reguler (`.idx`) dan chunk jarak jauh yang di-cache. |
| **Kosongkan Cache RAM / Disk** | — | — | Membebaskan irisan dan indeks yang di-cache seketika tanpa menyentuh berkas seismik Anda. |

## Mode akses penyimpanan lokal

Di bawah **Backend I/O Lokal (Local I/O Backend)**, Anda dapat memilih cara berkas lokal dibaca:

- **`Auto`** *(disarankan)* — Secara otomatis memilih akses memori langsung yang cepat pada SSD lokal dan pembacaan ber-chunk ramah jaringan pada drive klaster bersama (Lustre / NFS).
- **`Mmap`** — Terbaik untuk drive NVMe / SSD lokal yang cepat.
- **`Pread`** — Beralih ke mode ini jika penjelajahan terasa lambat di drive jaringan bersama (Lustre, GPFS, atau NFS).

## Manajemen indeks geometri (`.idx`)

Untuk survei SEG-Y tidak reguler berukuran besar (lebih dari 50.000 trace dengan bin kosong atau geometri non-persegi panjang), jendela **Cache & Penyimpanan** mencantumkan setiap volume yang dimuat beserta status geometrinya:

- Klik **Bangun .idx** untuk memindai header trace sekali saja dan menyimpan indeks geometri yang ringkas di cache disk lokal Anda.
- Anda dapat memantau progres dan membatalkan pengindeksan kapan saja tanpa membekukan antarmuka.
- Setelah dibangun, membuka ulang survei yang sama (bahkan melalui SSH atau S3) langsung menggunakan indeks yang di-cache.

## Lokasi penyimpanan pengaturan dan berkas cache

=== "macOS"

    - **Ruang kerja & pengaturan header SEG-Y:** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **Profil jarak jauh tersimpan (metadata non-rahasia):** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **Rahasia (kunci S3/GCS):** **Keychain** macOS
    - **Cache disk & indeks `.idx`:** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **Ruang kerja & pengaturan header SEG-Y:** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **Profil jarak jauh tersimpan (metadata non-rahasia):** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **Rahasia (kunci S3/GCS):** **Windows Credential Manager**
    - **Cache disk & indeks `.idx`:** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **Ruang kerja & pengaturan header SEG-Y:** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **Profil jarak jauh tersimpan (metadata non-rahasia):** `~/.config/SimpleSeismicViewer/profiles.json`
    - **Rahasia (kunci S3/GCS):** **Linux Secret Service** (GNOME Keyring / KWallet)
    - **Cache disk & indeks `.idx`:** `~/.cache/SimpleSeismicViewer/`
