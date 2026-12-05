# Berkontribusi & penulisan dokumentasi

Kontribusi — perbaikan bug, peningkatan format SEG-Y / Zarr, penyempurnaan UI, dan pembaruan dokumentasi — sangat kami sambut.

## Alur kerja kode

1. Fork repositori dan buat cabang fitur dari `main`:
   ```bash
   git checkout -b feat/my-change
   ```
2. Ikuti pemformatan `rustfmt` standar dan aturan `.editorconfig`.
3. Jaga kode khusus platform di balik `#[cfg(target_os = "...")]` agar build macOS, Linux, dan Windows tetap hijau.
4. Jalankan semua pemeriksaan otomatis sebelum membuka Pull Request:
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **Jangan pernah melakukan commit** dataset seismik besar (`.sgy`, `.segy`, `.zarr`, `.mdio`), cache `.idx`, atau kredensial.

## Panduan gaya dokumentasi

Halaman untuk pengguna (`Mulai`, `Alur Kerja`, `Referensi`, `Bantuan`) ditulis **untuk geofisikawan praktisi**, bukan insinyur perangkat lunak:

- Gunakan terminologi domain (*inline*, *crossline*, *irisan waktu*, *survei*, *hasil pemrosesan*, *iterasi FWI*).
- Simpan detail internal implementasi (`mmap`, `LRU`, `VPIDX001`, `statsV1`, `CancelToken`) di dalam **Untuk pengembang → Arsitektur**.
- Setiap halaman alur kerja harus menjawab satu tugas konkret, menunjukkan hasil yang diharapkan, memberikan langkah bernomor, dan diakhiri dengan **Jika terjadi masalah**.
- Verifikasi tautan dan pemformatan secara lokal sebelum melakukan commit:
  ```bash
  make docs-build   # menjalankan mkdocs build --strict
  make docs-serve   # pratinjau langsung di http://127.0.0.1:4400/
  ```
- Buat ulang tangkapan layar/GIF menggunakan dataset terbuka nyata (F3 Netherlands / Volve) + 4D sintetis melalui `./scripts/generate-docs-media.sh` (jaga GIF ≤ 3 MB dan PNG ≤ 600 KB, dengan jalur folder yang rapi di bilah status).
