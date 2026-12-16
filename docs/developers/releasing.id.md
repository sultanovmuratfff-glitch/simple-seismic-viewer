# Daftar periksa rilis GitHub

Proyek ini saat ini menggunakan Gitea lokal selama pengembangan aktif. Saat memublikasikan secara publik ke GitHub + GitHub Pages, lengkapi daftar periksa di bawah ini:

## 1. Buat repositori GitHub publik

- Buat `https://github.com/<github-user>/simple-seismic-viewer` (Lisensi MIT).
- Tambahkan topik repositori: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Unggah gambar **Social Preview** 1280×640 di **Settings → General → Social preview**.

## 2. Perbarui 4 lokasi URL

1. **`mkdocs.yml`** (bagian atas berkas):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: perbarui `pub const DOCS_URL` ke `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: perbarui `repository`, dan tambahkan `homepage` serta `documentation`.
4. **Tautan Docs & README**: ganti `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` di `README.md`, `docs/get-started/install.md`, `docs/help/support.md`, dan `docs/developers/changelog.md` dengan URL GitHub publik, lalu tambahkan lencana CI / Release / Docs ke `README.md`.

## 3. Aktifkan GitHub Pages & publikasikan rilis pertama

- Di GitHub **Settings → Pages**, atur **Source** ke **GitHub Actions** (`.github/workflows/docs.yml` sudah dikonfigurasi untuk MkDocs Material).
- Push `main` dan beri tag `v0.3.0` untuk memicu `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Tambahan portofolio & akademis (opsional)

- Tambahkan `CITATION.cff` dan hubungkan repositori ke **Zenodo** untuk lencana DOI permanen.
- Tambahkan halaman **Benchmarks** dengan angka time-to-first-inline dan peak-RAM yang dapat direproduksi (SSD lokal vs S3 vs SSH bastion).
- Rekam video panduan 60–90 detik untuk README / LinkedIn / resume.
