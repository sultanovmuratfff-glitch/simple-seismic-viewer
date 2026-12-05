# Buka SEG-Y dan perbaiki geometrinya

Berkas SEG-Y yang berasal dari berbagai perangkat lunak pemrosesan atau ekspor arsip tidak selalu menempatkan nomor **Inline** dan **Crossline** pada posisi byte standar Rev 1 (`189` dan `193`), dan beberapa alat menulis berkas **Little-endian** alih-alih standar **Big-endian**.

Simple Seismic Viewer menangani keduanya secara otomatis — dan menyediakan kontrol pratinjau langsung saat berkas memerlukan penyesuaian manual.

![Inspektor Header dan Struktur](../assets/headers-structure.png)

## 1. Deteksi otomatis (sebagian besar berkas)

Saat Anda membuka folder yang berisi berkas SEG-Y:

1. **Urutan byte dideteksi secara otomatis** (Big-endian atau Little-endian), termasuk penanda SEG-Y Rev 2 dan pemeriksaan header biner. Berkas Little-endian menampilkan lencana `LE` di **Objek Proyek**.
2. **Byte standar (`189 / 193`) diperiksa terlebih dahulu.** Jika membentuk grid 3D reguler, volume langsung terbuka tanpa konfirmasi apa pun.
3. **Jika byte standar tidak membentuk grid 3D**, penampil memindai sampel header trace untuk melihat apakah pasangan byte header lain membentuk grid 3D yang bersih.
   - Saat kecocokan yang meyakinkan ditemukan, spanduk biru muncul di bagian atas ruang kerja Anda:
     > *`survey.sgy: Inline/crossline tidak ditemukan di byte standar (189/193). Ditemukan grid 3D menggunakan byte 9 / 21 (est. 651 × 951).`*
   - Klik **Gunakan ini (Use these)** untuk membuka ulang kubus seketika sebagai volume 3D, **Detail...** untuk memeriksa nilainya terlebih dahulu, atau **Biarkan apa adanya (Keep as is)** jika berkas tersebut memang lintasan 2D.

## 2. Atur byte header kustom secara manual (dengan pratinjau langsung)

Jika Anda mengetahui posisi byte persisnya dari laporan pemrosesan atau header EBCDIC (atau ingin memverifikasinya):

1. Klik dataset di **Objek Proyek**, lalu klik ikon **Header / Struktur** (ikon tabel) di rel kiri.
2. Buka bagian **Geometri & Urutan Byte (Geometry & Byte Order)** di bawah Header Teks EBCDIC.
3. Pilih **Urutan byte** (`Otomatis`, `Big-endian`, atau `Little-endian`) jika diperlukan.
4. Masukkan **Byte inline** dan **Byte crossline** berbasis 1 — atau klik **Deteksi otomatis** agar penampil mencari kembali, atau **Standar (189 / 193)** untuk mengembalikan byte standar.
5. Buka **Lanjutan (CDP X/Y, skalar, ukuran integer)** jika berkas Anda menggunakan `int16` alih-alih `int32`, atau menyimpan **CDP X / CDP Y** atau **Skalar koordinat** di posisi non-standar.
6. Periksa **pratinjau langsung** tepat di bawah kotak input:
   - Hijau: **Grid reguler 3D** dengan jumlah inline × crossline yang tepat.
   - Kuning: **Grid tidak reguler 3D** — penampil akan membangun indeks geometri kecil sekali saja dan menyimpannya di cache disk.
   - Merah: **Nilai tampak konstan atau tidak cocok** — sesuaikan nomor byte sebelum menerapkan.
7. Secara opsional centang **Gunakan untuk semua berkas SEG-Y di folder ini** jika semua berkas dalam pengiriman tersebut berbagi tata letak header yang sama.
8. Klik **Terapkan & Buka Ulang (Apply & Reopen)**.

## 3. Cara pengaturan diingat

Pengaturan disimpan otomatis per folder dengan prioritas **berkas → folder → otomatis**:

- Pengaturan yang diterapkan ke satu berkas hanya diingat untuk berkas tersebut.
- Mencantumkan centang **Gunakan untuk semua berkas SEG-Y di folder ini** berlaku untuk semua berkas SEG-Y di folder itu yang tidak memiliki pengaturan khusus per berkas.
- Tidak ada pengaturan global lintas folder yang tidak terkait, sehingga survei SEG-Y standar di proyek lain tidak pernah terpengaruh.
- Klik **Atur ulang ke otomatis / standar** kapan saja untuk menghapus pengaturan kustom suatu berkas.

## 4. Survei tidak reguler & pengindeksan

Jika survei 3D Anda memiliki trace yang hilang, sudut kosong, atau geometri akuisisi non-persegi panjang:

- Survei kecil dan menengah (hingga 50.000 trace) diindeks secara otomatis saat dibuka.
- Survei tidak reguler yang lebih besar langsung terbuka dalam mode **fallback 2D** sehingga Anda tidak perlu menunggu pada koneksi jaringan atau klaster yang lambat. Untuk membangun indeks 3D yang tepat sesuai permintaan, buka **Alat → Cache & Penyimpanan...** lalu klik **Bangun .idx** di samping volume tersebut. Indeks disimpan di cache disk lokal sehingga survei terbuka seketika pada kunjungan berikutnya.

## Jika terjadi masalah

- **Penampang terlihat acak atau diagonal:** Inline dan Crossline mungkin tertukar, atau salah satunya merupakan bidang 2-byte (`int16`) alih-alih 4-byte (`int32`). Buka **Geometri & Urutan Byte → Lanjutan** dan periksa 6 baris pertama pada tabel pratinjau langsung.
- **Amplitudo trace terlihat seperti derau acak atau lonjakan besar (`1e+38`):** Berkas kemungkinan **Little-endian** (atau kode format sampel header biner salah). Coba alihkan **Urutan byte** antara **Big-endian** dan **Little-endian** di **Geometri & Urutan Byte**.
- **Survei saya memiliki banyak offset per bin Inline/Crossline (pre-stack / 5D):** Buka **Filter Header** di **Objek Jendela** (atau di **Header / Struktur**) untuk menyaring berdasarkan `Offset`, `CDP`, atau byte kustom apa pun, atau ubah penanganan duplikat menjadi **Rata-rata stack (Mean stack)**.
