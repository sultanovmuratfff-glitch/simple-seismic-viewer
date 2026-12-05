# Tur antarmuka

Simple Seismic Viewer diatur dalam lima area rapi agar Anda dapat menjaga beberapa tampilan, header, dan koneksi jarak jauh tetap mudah dijangkau tanpa berantakan.

![Ruang Kerja Simple Seismic Viewer](../assets/2d-exploration.png)

## 1. Rel ikon kiri

Strip sempit di sisi paling kiri memungkinkan Anda berpindah konteks dalam sekali klik:

- **Ruang Kerja `1`–`15`**: Lima belas ruang kerja independen berkode warna yang diingat otomatis untuk setiap folder proyek. Gunakan Ruang Kerja 1 untuk pengirisan 3D umum, Ruang Kerja 2 untuk perbandingan QC, Ruang Kerja 3 untuk animasi 4D, dan seterusnya.
- **Header / Struktur** *(ikon tabel)*: Beralih ke area utama untuk memeriksa header teks/biner/trace SEG-Y, memperbaiki lokasi byte geometri, atau menelusuri hierarki dan atribut Zarr/MDIO.
- **Tampilkan/Sembunyikan Objek Proyek** *(ikon bilah sisi)*: Menampilkan atau menyembunyikan bilah sisi Objek Proyek (++cmd+backslash++ di macOS, ++ctrl+backslash++ di Windows/Linux, atau ++shift+f11++).
- **Pengaturan** *(ikon roda gigi di bawah)*: Membuka pengaturan **Cache & Penyimpanan / I/O Jaringan**.

## 2. Bilah sisi Objek Proyek

Menampilkan setiap dataset yang ditemukan di folder lokal atau jarak jauh saat ini, dikelompokkan ke dalam **Animasi 4D**, **SEG-Y**, **Zarr / MDIO**, dan volume **Turunan (Derived)**:

- **Klik** dataset untuk memilihnya pada tampilan **Header / Struktur**.
- **Seret** dataset atau animasi 4D mana saja ke panel viewport untuk menampilkannya atau menumpuknya sebagai lapisan.
- Lencana kecil di samping nama SEG-Y menandakan pengaturan baca khusus (misalnya `LE` untuk Little-endian atau `9/21` untuk byte inline/crossline kustom).
- Tautan simbolis (symlink) di dalam folder lokal diikuti secara otomatis dan ditandai dengan ikon tautan.

## 3. Bilah ruang kerja & grid (`Tata Letak: N × M`)

Di bagian atas ruang kerja:

- Atur grid viewport **`N × M`** apa saja (misalnya `1 × 2` untuk perbandingan berdampingan atau `2 × 2` untuk Inline / Crossline / Irisan Waktu / 3D).
- Seret pembatas antar panel untuk mengubah ukurannya, atau klik **Sesuaikan (Fit)** untuk mengembalikan proporsi yang sama.
- Aktifkan **Tautkan (Link)** pada masing-masing viewport untuk menyinkronkan indeks irisan, zoom, geser, orientasi kamera 3D, dan pemutaran frame 4D.

## 4. Bilah alat viewport & Objek Jendela

Setiap panel viewport memiliki bilah header ringkasnya sendiri:

- **Objek Jendela** *(ikon daftar)*: Membuka laci kontrol per panel untuk menyesuaikan **Penguatan (Gain)**, **Klip** (`Sim %`, `Asim %`, `Manual`), **Skala Warna**, **Warna / Wiggle / Polaritas**, **Campuran Lapisan**, **Filter Header**, dan visibilitas bidang **Kubus 3D**.
- **Sumbu Irisan & Langkah**: Pilih **Inline**, **Crossline**, **Irisan Z (Time Slice)**, atau **Irisan Bebas**, melangkah dengan `<` / `>`, dan atur ukuran langkah.
- **Peregangan & `1:1`**: Sesuaikan peregangan horizontal (`L:`) dan vertikal (`T:`) secara terpisah, klik **Atur Ulang (Reset)**, atau kunci rasio aspek **`1:1`** asli.
- **Overlay**: Aktifkan/nonaktifkan **Skala Warna**, **Garis Z** (garis grid), **Plot Header** (offset, CDP X, elevasi, dll.), dan mode **`2D` / `3D`**.

## 5. Bilah status bawah

- **Kiri — Pil Jarak Jauh**: Menunjukkan apakah Anda sedang menjelajahi folder lokal atau lokasi SSH/Cloud jarak jauh. Klik kapan saja untuk membuka **Koneksi Jarak Jauh** (++cmd+shift+o++ / ++ctrl+shift+o++).
- **Tengah — Pesan status**: Melaporkan tindakan terakhir atau peringatan apa pun (arahkan kursor untuk membaca jalur atau pesan panjang).
- **Kanan — Indikator Cache & Jaringan**: Throughput jaringan langsung, transfer aktif, serta penggunaan cache memori/disk. Klik untuk membuka pengaturan **Cache & Penyimpanan**.
