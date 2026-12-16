# Instal Simple Seismic Viewer

Simple Seismic Viewer didistribusikan sebagai satu aplikasi mandiri untuk **macOS**, **Windows**, dan **Linux** — tidak memerlukan lingkungan Python, basis data, maupun instalasi sisi server di klaster Anda.

Unduh arsip rilis terbaru untuk sistem operasi Anda dari [halaman Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Unduh citra disk `.dmg` untuk Mac Anda:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Klik dua kali `.dmg` dan seret **Simple Seismic Viewer.app** ke dalam **Applications**.
    3. Jalankan **Simple Seismic Viewer** dari Applications atau Spotlight.

    !!! note "Pemberitahuan Gatekeeper macOS saat peluncuran pertama"
        Karena paket rilis belum dinotarisasi oleh Apple, macOS mungkin menampilkan *"Simple Seismic Viewer cannot be opened because the developer cannot be verified"*.

        Untuk membukanya sekali (macOS akan mengingat pilihan Anda setelahnya):

        - **Opsi A (Finder):** Klik kanan **Simple Seismic Viewer.app** di **Applications** → **Open** → klik **Open** pada dialog.
        - **Opsi B (Terminal):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Unduh `SimpleSeismicViewer-<version>-windows-x86_64.zip` dari **Releases**.
    2. Klik kanan berkas `.zip` → **Extract All...** lalu pilih folder mana saja (misalnya `C:\Tools\SimpleSeismicViewer`).
    3. Klik dua kali `simple-seismic-viewer.exe` untuk memulai.

    !!! tip "Windows SmartScreen"
        Jika Windows Defender SmartScreen meminta konfirmasi saat pertama kali dijalankan, klik **More info** → **Run anyway**.

=== "Linux"

    1. Unduh `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (atau `linux-arm64.tar.gz` untuk workstation ARM).
    2. Ekstrak dan jalankan:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. Secara opsional, pindahkan biner ke `PATH` Anda:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Persyaratan

- **Sistem operasi:** macOS 12+, Windows 10/11 (64-bit), atau desktop Linux modern apa pun (X11 atau Wayland dengan OpenGL 3.3+).
- **Memori:** RAM 4 GB sudah sangat memadai — bahkan untuk survei 100 GB+, karena hanya irisan yang Anda lihat yang dimuat.
- **Untuk akses klaster HPC:** OpenSSH standar (`ssh`) yang terpasang di komputer Anda (sudah terintegrasi di macOS, Windows 10/11, dan Linux).

## Langkah selanjutnya

Siap membuka kubus pertama Anda? Ikuti [Survei pertama Anda dalam 5 menit](first-survey.md).

!!! info "Kompilasi dari sumber"
    Jika Anda lebih memilih mengompilasi aplikasi sendiri, lihat [Kompilasi dari sumber](../developers/build-from-source.md).
