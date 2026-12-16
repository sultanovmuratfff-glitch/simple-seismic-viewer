# Catatan perubahan

Semua perubahan penting yang terlihat pengguna, rilis, dan perbaikan dicatat di [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) mengikuti [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) dan [Semantic Versioning](https://semver.org/).

## Sorotan terbaru (Unreleased)

- **Pembacaan SEG-Y Cerdas:** Deteksi otomatis Big-endian / Little-endian, dekode format sampel Rev 1 & Rev 2 lengkap, Extended Textual File Headers, lokasi byte header yang dapat dikonfigurasi dengan pratinjau langsung, spanduk deteksi otomatis geometri sekali klik, dan persistensi per berkas / per folder.
- **Modernisasi UI/UX & Rebranding:** Berganti nama menjadi **Simple Seismic Viewer** dengan sistem ikon Phosphor terpadu, ikon aplikasi kustom Stratified Subsurface Slice, tampilan kosong yang bersih, dan dokumentasi MkDocs Material satu baris.
- **HPC SSH/SFTP & Penyimpanan Cloud:** Pusat Koneksi Jarak Jauh bergaya VS Code terpadu dengan `~/.ssh/config` (`ProxyJump`, `ControlMaster`, 2FA), S3 / Yandex Cloud / GCS / HTTPS, penyimpanan rahasia OS Keychain, serta streaming Zarr v2/v3 + MDIO v0/v1 (termasuk ZFP).
- **Animasi 4D & Pencampuran Multi-Lapisan:** Scrubber iterasi 4D dengan pemantauan folder **Langsung (Live)**, pencampuran Tirai Geser / Wiggle di atas Warna / Papan Catur / Alfa, serta volume Selisih / Norma instan.
