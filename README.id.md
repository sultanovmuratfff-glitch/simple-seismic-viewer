<p align="center">
  <img src="assets/logo-badge.png" alt="Logo Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <strong>Bahasa Indonesia</strong>
</p>

<p align="center">
  Buka, jelajahi, dan bandingkan <strong>survei seismik 2D, 3D, dan 4D</strong> dalam hitungan detik — di laptop Anda, klaster HPC, atau penyimpanan cloud.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Rilis" /></a>
  <a href="docs/index.id.md"><img src="https://img.shields.io/badge/docs-Panduan%20Pengguna-0052a4.svg" alt="Dokumentasi" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Platform" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Lisensi MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Eksplorasi Seismik 3D Simple Seismic Viewer" width="920" />
</p>

## Mengapa Simple Seismic Viewer

Memeriksa kubus seismik seharusnya tidak berarti:

- **Menyalin terabita data dari klaster** hanya untuk memeriksa beberapa inline atau mengecek geometri header.
- **Berjuang dengan sesi VNC / X11 yang lambat** melalui VPN hanya untuk melihat uji migrasi.
- **Membuka perangkat lunak interpretasi yang berat** (atau menulis skrip Python sekali pakai) hanya untuk membandingkan dua hasil pemrosesan.

Simple Seismic Viewer adalah satu aplikasi desktop ringan yang membuka survei 100 GB+ secara instan — hanya membaca irisan yang sedang Anda lihat, tanpa mengubah berkas asli Anda.

## Fitur Unggulan

- **Buka survei raksasa seketika:** Jelajahi folder **SEG-Y**, **Zarr**, dan **MDIO** secara langsung. Deteksi otomatis Big/Little-endian dan deteksi otomatis byte geometri sekali klik menangani pengiriman SEG-Y non-standar dengan bersih.
- **Bekerja langsung di klaster HPC & penyimpanan cloud:** Hubungkan melalui **SSH** (menggunakan `~/.ssh/config`, bastion host, dan 2FA Anda seperti biasa) atau buka bucket **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage**, dan **HTTPS** dengan penyimpanan kredensial OS Keychain.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Pusat Koneksi Jarak Jauh" width="880" />
</p>

- **Bandingkan dua hasil pemrosesan:** Tautkan viewport berdampingan, campurkan lapisan dengan **Tirai Geser (Swipe Curtain)** yang dapat diseret, **Wiggle di atas Warna**, **Alfa**, atau **Papan Catur (Checkerboard)**, atau hitung volume **Selisih (`A − B`)** dan **Norma** secara instan di tempat.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Ruang Kerja Perbandingan Tertaut Berdampingan" width="880" />
</p>

- **Pantau evolusi 4D & pekerjaan klaster secara langsung:** Ubah rangkaian kubus 3D (pembaruan kecepatan FWI, iterasi RTM, atau vintage 4D) menjadi **Animasi 4D** yang mulus dengan skala warna terkunci dan pemantauan folder **Langsung (Live)**.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="Animasi Seismik 4D 60-Iterasi dalam Tampilan Potongan 3D" width="880" />
</p>

- **QC seismik & inspeksi header cepat:** Klik trace mana saja untuk melihat **gelombang 1D**, **spektrum FFT**, **AGC**, dan filter **bandpass Ormsby**; ukur jarak dan waktu tempuh dengan **Penggaris (Ruler)**; periksa header EBCDIC/Biner/Trace serta sesuaikan **Geometri & Urutan Byte** dengan pratinjau langsung.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Inspektor Header dan Geometri" width="880" />
</p>

- **15 ruang kerja persisten per folder:** Susun grid `N × M` kustom yang disimpan otomatis untuk setiap folder proyek lokal maupun jarak jauh.

## Coba dalam 5 menit

1. **Unduh** paket untuk **macOS** (`.dmg`), **Windows** (`.zip`), atau **Linux** (`.tar.gz`) dari [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — lihat [Instalasi](docs/get-started/install.id.md).
2. **Buka folder proyek:** Tekan `Cmd+O` / `Ctrl+O` untuk folder lokal, `Cmd+Shift+O` / `Ctrl+Shift+O` untuk klaster SSH atau bucket cloud, atau seret folder ke jendela.
3. **Seret survei ke viewport** dan telusuri Inline, Crossline, Irisan Waktu, atau beralih ke **3D**.

Ikuti panduan langkah demi langkah [Survei pertama Anda dalam 5 menit](docs/get-started/first-survey.id.md).

## Kompatibel dengan

- **Format seismik:** SEG-Y (Big & Little-endian, byte header kustom), Zarr, dan MDIO — [detail](docs/reference/formats-segy.id.md)
- **Penyimpanan lokal & bersama:** drive laptop, SSD eksternal, Lustre / NFS
- **Klaster jarak jauh:** SSH / SFTP langsung — [panduan](docs/workflows/hpc-cluster.id.md)
- **Penyimpanan cloud:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [panduan](docs/workflows/cloud-storage.id.md)

## Dokumentasi

- [Mulai](docs/get-started/install.id.md) — Instalasi, panduan 5 menit, dan tur antarmuka
- [Alur Kerja](docs/workflows/segy-geometry.id.md) — Memperbaiki byte header SEG-Y, HPC SSH, Cloud, Bandingkan hasil, 4D Langsung, QC Trace
- [Referensi](docs/reference/formats-segy.id.md) — Format, byte SEG-Y, Pengaturan, Pintasan keyboard & trackpad, Glosarium
- [Bantuan](docs/help/troubleshooting.id.md) — Pemecahan Masalah & FAQ, Privasi & keamanan data

Pratinjau situs dokumentasi lengkap secara lokal di port `4400`:

```bash
make docs-serve
# atau: ./scripts/serve-docs.sh
```

## Untuk pengembang

Dibangun dengan Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). Lihat [Arsitektur](docs/developers/architecture.id.md), [Kompilasi dari sumber](docs/developers/build-from-source.id.md), dan [Berkontribusi](CONTRIBUTING.md).

## Kredit data & Lisensi

- Dataset seismik terbuka yang dirujuk dalam tutorial dan pameran: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) dan **Volve** (Equinor dan mantan mitra lisensi Volve, Equinor Open Data Licence).
- Simple Seismic Viewer dilisensikan di bawah [Lisensi MIT](LICENSE).
