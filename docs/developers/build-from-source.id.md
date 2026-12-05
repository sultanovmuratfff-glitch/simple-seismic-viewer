# Kompilasi dari sumber

Simple Seismic Viewer adalah ruang kerja Cargo standar (Rust edisi 2021).

## Prasyarat

- **Toolchain Rust:** Instal melalui [rustup](https://rustup.rs/) (Rust stabil 1.85+ disarankan).
- **Alat kompilasi C/C++** (diperlukan oleh codec kompresi `zfp` di dalam `zarrs`):
  - **macOS:** `xcode-select --install` dan `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (beban kerja C++) + `cmake`

## Kompilasi & jalankan

```bash
cargo build --release --locked
cargo run --release
```

## Perintah verifikasi

Jalankan semua pemeriksaan sebelum mengajukan Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Pratinjau dokumentasi secara lokal

Dokumentasi dibangun dengan **MkDocs Material**. Skrip pembantu menyiapkan `.venv-docs` terisolasi secara otomatis dan menyajikannya di port `4400`:

```bash
make docs-serve
# atau:
./scripts/serve-docs.sh
```

Untuk menjalankan pemeriksaan build ketat (gagal jika ada tautan rusak atau kesalahan navigasi):

```bash
make docs-build
```

## Migrasi dari `ViscopuppyViewer`

Jika Anda sebelumnya menjalankan build lawas `ViscopuppyViewer`, Simple Seismic Viewer otomatis melakukan migrasi satu kali yang non-destruktif untuk `config_v2.txt`, `profiles.json`, cache disk, dan rahasia OS Keychain saat peluncuran pertama.
