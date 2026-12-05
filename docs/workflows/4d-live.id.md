# Pantau iterasi FWI / RTM secara langsung (4D)

Saat menjalankan iterasi **Full Waveform Inversion (FWI)**, **RTM**, atau pemantauan reservoir **time-lapse 4D**, Anda sering memiliki puluhan kubus 3D (`vp_iter_000.sgy`, `vp_iter_001.sgy`, ...) yang tersimpan di folder lokal atau klaster. Simple Seismic Viewer mengubahnya menjadi animasi 4D yang mulus — dan dapat memantau folder secara langsung saat klaster Anda menulis iterasi baru.

![Animasi Seismik 4D 60-Iterasi dalam Tampilan Potongan 3D](../assets/4d-animation.gif)

## 1. Buat rangkaian animasi 4D

1. Buka folder lokal atau jarak jauh yang berisi kubus iterasi Anda (misalnya melalui [SSH di klaster HPC Anda](hpc-cluster.md)).
2. Pilih **Alat → Animasi 4D...** untuk membuka **Pembuat Animasi 4D**.
3. Beri nama rangkaian (seperti `Pembaruan Kecepatan FWI`), filter/pilih kubus iterasi Anda secara berurutan, lalu klik **Simpan (Save)**.
4. Rangkaian akan muncul di bawah **Animasi 4D** pada **Objek Proyek**. Seret ke viewport 2D atau 3D mana saja.

!!! tip "Penamaan konsisten menghemat waktu"
    Nama berkas dengan angka nol di depan seperti `vp_iter_000.sgy`, `vp_iter_001.sgy`, ..., `vp_iter_059.sgy` otomatis terurut secara numerik dengan tepat.

## 2. Geser, putar, dan kunci skala warna

Setelah rangkaian 4D dimuat ke viewport, **Scrubber 4D** muncul di bagian bawah panel:

- Klik **Putar / Jeda (Play / Pause)** atau seret penggeser frame untuk melangkah antar iterasi dalam 2D atau 3D (termasuk mode **Potongan 3D / Cutaway**).
- Sesuaikan **FPS** dan aktifkan **Ulangi (Loop)** sesuai kebutuhan.
- Aktifkan **Klip Terkunci (Clip Locked)** agar skala warna tetap konstan di semua frame — ini memastikan Anda melihat evolusi kecepatan atau amplitudo yang sebenarnya, bukan penskalaan otomatis per frame.
- Letakkan dua viewport berdampingan (`Tata Letak: 1 × 2`), aktifkan **Tautkan (Link)**, dan amati Inline 2D serta Potongan 3D beranimasi secara serempak.

## 3. Ikuti pekerjaan klaster yang sedang berjalan dalam mode Langsung

1. Aktifkan **Langsung (Live)** pada Scrubber 4D.
2. Setiap beberapa detik, Simple Seismic Viewer memeriksa folder (lokal atau SSH/Cloud jarak jauh) untuk berkas baru atau yang diperbarui yang cocok dengan rangkaian Anda dan otomatis menambahkan iterasi baru saat tersedia.
3. Karena hanya irisan yang terlihat pada setiap frame yang dibaca, Anda dapat memantau proses FWI multi-terabita dari laptop tanpa memperlambat klaster.

## Jika terjadi masalah

- **Kecerahan frame melonjak dari satu iterasi ke iterasi berikutnya:** Aktifkan **Klip Terkunci (Clip Locked)** pada Scrubber 4D, atau atur rentang `[Min, Maks]` **Manual** di **Objek Jendela**.
- **Iterasi baru tidak muncul dalam mode Langsung:** Pastikan pekerjaan klaster telah selesai menulis dan menutup berkas (berkas parsial yang masih ditulis mungkin memiliki header yang belum lengkap hingga di-flush). Klik ikon segarkan (refresh) di **Objek Proyek** untuk memaksa pemindaian ulang segera.
