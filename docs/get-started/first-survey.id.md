# Survei pertama Anda dalam 5 menit

Panduan singkat ini akan memandu Anda dari membuka folder data seismik hingga mengiris dalam 2D, memutar kubus 3D, dan memeriksa spektrum trace.

## 1. Siapkan survei contoh

Anda dapat menggunakan folder apa saja di komputer Anda yang berisi satu atau lebih dataset `.sgy` / `.segy`, Zarr, atau MDIO.

Jika Anda belum memiliki survei siap pakai, survei seismik 3D terbuka **Netherlands Offshore F3 Block** (disediakan oleh dGB Earth Sciences / NLOG di bawah lisensi CC BY-SA) adalah dataset uji yang ideal:

- Unduh volume SEG-Y 3D F3 dari [TerraNubis (F3 Demo)](https://terranubis.com/datainfo/F3-Demo-2023) dan simpan di folder seperti `~/Seismic/F3_Netherlands/`.

## 2. Buka folder proyek

Simple Seismic Viewer bekerja berdasarkan **folder proyek**, bukan berkas tunggal yang terpisah — setiap dataset di dalam folder muncul di bilah sisi **Objek Proyek (Project Objects)**, dan tata letak ruang kerja Anda disimpan otomatis per folder.

=== "macOS"
    Tekan ++cmd+o++ atau pilih **Berkas → Buka Folder Lokal...** (atau seret folder dari Finder ke jendela).

=== "Windows"
    Tekan ++ctrl+o++ atau pilih **Berkas → Buka Folder Lokal...** (atau seret folder dari File Explorer ke jendela).

=== "Linux"
    Tekan ++ctrl+o++ atau pilih **Berkas → Buka Folder Lokal...** (atau seret folder dari pengelola berkas ke jendela).

![Eksplorasi Seismik 2D](../assets/2d-exploration.png)

## 3. Tampilkan penampang 2D dan telusuri irisan

1. Seret survei 3D Anda dari **Objek Proyek** di sebelah kiri ke viewport utama.
2. Gunakan bilah alat viewport di bagian atas panel:
   - Beralih antara **Inline**, **Crossline**, **Irisan Z (Time Slice)**, dan **Irisan Bebas (Arbitrary Cut)**.
   - Klik `<` / `>` untuk melangkah antar irisan, atau ubah ukuran langkah di sebelah panah.
   - Aktifkan **1:1** untuk mengunci rasio aspek asli, atau klik ikon palet untuk menampilkan **Skala Warna (Colorbar)**.
3. Geser (pan) dengan menyeret pada penampang, dan perbesar/perkecil (zoom) dengan roda gulir mouse atau cubitan trackpad.

!!! tip "Kubus Anda terlihat acak atau terbuka sebagai lintasan 2D?"
    Beberapa ekspor SEG-Y menyimpan nomor inline dan crossline di byte header non-standar. Jika Simple Seismic Viewer mendeteksi grid 3D di lokasi byte lain, spanduk biru muncul di bagian atas ruang kerja — klik **Gunakan ini (Use these)** untuk memperbaikinya dalam sekali klik. Lihat [Buka SEG-Y dan perbaiki geometrinya](../workflows/segy-geometry.md).

## 4. Beralih ke kubus 3D interaktif

1. Klik tombol **`2D` / `3D`** di sudut kanan atas bilah viewport.
2. Seret untuk memutar (orbit) kubus 3D dan gulir/cubit untuk zoom.
3. Buka **Objek Jendela (Window Objects)** (ikon daftar di kiri atas viewport) untuk mengaktifkan/menonaktifkan bidang **Inline**, **Crossline**, dan **Z** secara terpisah, mengaktifkan mode **Potongan (Cutaway)**, atau mengiris sepanjang **Bidang Potong (Cut Plane)** bebas.

![Tampilan Kubus 3D](../assets/3d-cube.png)

## 5. Periksa satu trace dan spektrumnya

1. Beralih kembali ke **2D** dan klik di mana saja pada penampang seismik.
2. Panel **Trace 1D** akan terbuka menampilkan bentuk gelombang tepat di lokasi tersebut beserta spektrum **Amplitudo & Fase FFT**-nya.
3. Coba aktifkan **AGC** atau sesuaikan batas frekuensi **Bandpass (`f1`–`f4`)** untuk menguji filter secara langsung.
4. Tekan ++esc++ saat Anda ingin menutup inspektor trace 1D.

## Langkah selanjutnya

- Ikuti [Tur antarmuka](interface-tour.md) selama 2 menit untuk melihat letak setiap kontrol.
- Hubungkan ke klaster Anda di [Lihat data di klaster HPC](../workflows/hpc-cluster.md).
- Bandingkan dua hasil pemrosesan berdampingan di [Bandingkan dua hasil pemrosesan](../workflows/compare-runs.md).
