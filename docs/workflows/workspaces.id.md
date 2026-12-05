# Atur ruang kerja dan tampilan tertaut

Saat melakukan QC pada survei nyata, Anda sering ingin membuka beberapa tampilan sekaligus — Inline, Crossline, Irisan Waktu, Potongan 3D, dan grid perbandingan. Simple Seismic Viewer memberi Anda **15 ruang kerja persisten** untuk setiap folder proyek.

## 1. Beralih antara 15 ruang kerja independen

- Klik angka **`1`–`15`** pada rel ikon kiri.
- Setiap ruang kerja memiliki titik warna sendiri, tata letak grid (`N × M`), dataset yang dimuat, skala warna, kliping, dan posisi irisan.
- Semuanya disimpan otomatis **per folder** (lokal atau jarak jauh). Saat Anda membuka ulang folder tersebut minggu depan, seluruh 15 ruang kerja kembali persis seperti saat Anda meninggalkannya.

## 2. Bangun grid `N × M` kustom

1. Di bilah ruang kerja atas, atur **`Tata Letak: Baris × Kolom`** (hingga `20 × 20`).
2. Seret batas antar panel untuk memberi satu tampilan lebih banyak ruang — atau sesuaikan dimensi piksel persis **`Jend: L × T`** untuk panel aktif.
3. Jika panel Anda lebih besar dari layar, bilah gulir muncul secara otomatis sehingga Anda dapat menggeser di sekitar dinding ruang kerja yang besar.
4. Klik **Sesuaikan (Fit)** kapan saja untuk mengatur ulang semua panel ke proporsi yang sama di dalam jendela.

## 3. Tautkan viewport agar bergerak bersamaan

Klik tombol **Tautkan (Link)** di bilah alat dua atau lebih viewport untuk menyinkronkannya:

- Melangkah pada **Inline**, **Crossline**, atau **Irisan Waktu** memperbarui semua panel tertaut secara bersamaan.
- **Geser (pan) dan zoom** tetap terkunci di seluruh penampang 2D yang tertaut.
- **Orbit kamera 3D dan zoom** tetap tersinkronisasi di seluruh kubus 3D yang tertaut.
- **Pemutaran animasi 4D** tetap serempak di seluruh panel yang tertaut.

!!! tip "Tata letak QC 4-panel yang disarankan (`2 × 2`)"
    - Kiri atas: **Inline** (2D, Tertaut)
    - Kanan atas: **Crossline** (2D, Tertaut)
    - Kiri bawah: **Irisan Waktu (Time Slice)** (2D, Tertaut)
    - Kanan bawah: **Potongan 3D (3D Cutaway)** (3D, Tertaut)

    Simpan ini di **Ruang Kerja 1**, dan gunakan **Ruang Kerja 2** sebagai grid perbandingan `1 × 2`!
