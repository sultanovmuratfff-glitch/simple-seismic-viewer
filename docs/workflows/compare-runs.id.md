# Bandingkan dua hasil pemrosesan

Baik saat Anda membandingkan **PSTM vs PSDM**, memeriksa **sebelum dan sesudah denoising**, atau meninjau **model kecepatan yang ditumpuk di atas citra seismik**, Simple Seismic Viewer menyediakan tiga cara cepat untuk membandingkan dataset: panel berdampingan yang tertaut, pencampuran lapisan dalam satu panel, dan volume Selisih / Norma instan.

![Ruang Kerja Perbandingan Tertaut Berdampingan](../assets/compare-runs.png)

## Opsi 1 — Tampilan berdampingan yang tertaut

1. Di bilah ruang kerja atas, atur **`Tata Letak: 1 × 2`**.
2. Seret Hasil A (misalnya `pstm_stack.sgy`) ke Jendela `#1`, dan Hasil B (`psdm_stack.sgy`) ke Jendela `#2`.
3. Klik tombol **Tautkan (Link)** di bilah alat kanan atas kedua jendela.
4. Kini melangkah antar irisan, menggeser, memperbesar, atau memutar dalam 3D akan menggerakkan kedua jendela secara bersamaan.

## Opsi 2 — Tumpuk dan geser dalam satu jendela

1. Seret **kedua** Hasil A dan Hasil B ke jendela viewport yang **sama**.
2. Buka **Objek Jendela (Window Objects)** (ikon daftar di kiri atas viewport).
3. Sesuaikan setiap lapisan secara terpisah — misalnya, beri model kecepatan skala warna sekuensial (**Turbo** atau **Viridis**) dengan kliping **Asim %**, dan biarkan citra seismik dalam **Skala Abu-Abu** atau **Merah-Putih-Biru** dengan kliping **Sim %**.
4. Pilih mode **Campuran Lapisan (Layer Blend)**:

| Mode campuran | Paling cocok untuk |
| :--- | :--- |
| **Tirai Geser (Swipe Curtain)** | Menyeret pembatas vertikal atau horizontal bolak-balik di atas penampang untuk membandingkan sebelum/sesudah pemrosesan secara langsung. |
| **Wiggle di atas Warna** | Menampilkan wiggle seismik di atas atribut berwarna, model kecepatan, atau kubus impedansi. |
| **Alfa (Alpha)** | Pencampuran transparansi halus antara dua kubus (sangat baik untuk kecepatan yang ditumpuk pada reflektivitas). |
| **Papan Catur (Checkerboard)** | Ubin bergantian dari Dataset A dan Dataset B untuk memeriksa keselarasan reflektor di seluruh penampang. |
| **Berselang-seling (Interleaved)** | Blok trace bergantian dari A dan B untuk mendeteksi pergeseran fase atau waktu yang halus. |

## Opsi 3 — Hitung volume Selisih atau Norma secara instan

Ketika perubahan halus sulit terlihat dengan mata telanjang, hitung volume selisih virtual — **tidak ada yang ditulis ke disk**, dan setiap irisan dihitung seketika:

1. Pilih **Alat → Selisih / Norma...**.
2. Pilih **Objek A** dan **Objek B** (keduanya harus memiliki dimensi grid yang sama).
3. Pilih metrik:
   - **`Mentah (A - B)`** — selisih amplitudo bertanda (menunjukkan sinyal residu dan polaritas).
   - **`Absolut |A - B|`** — magnitudo absolut perubahan.
   - **`L1 per Trace`** / **`L2 per Trace`** / **`RMS per Trace`** — norma misfit per trace untuk QC kuantitatif cepat.
4. Beri nama volume turunan dan klik **Buat (Create)**. Volume akan muncul di bawah **Turunan (Derived)** pada **Objek Proyek** — seret ke viewport 2D atau 3D mana saja seperti dataset biasa.

!!! tip "Kunci skala warna untuk perbandingan yang adil"
    Di **Objek Jendela**, ubah kliping dari `Sim %` ke **`Manual`** dan masukkan rentang `[Min, Maks]` yang sama pada kedua jendela (atau pada volume Selisih) agar perubahan amplitudo tidak tersembunyi oleh penskalaan ulang otomatis per irisan.

## Jika terjadi masalah

- **"Ketidakcocokan dimensi" saat membuat volume Selisih:** Kedua dataset harus memiliki jumlah inline, crossline, dan sampel per trace yang sama. Periksa dimensi setiap dataset di **Header / Struktur**.
- **Dua lapisan tampak tidak sejajar pada Tirai Geser:** Pastikan kedua berkas memiliki penomoran inline/crossline dan waktu mulai (`t0`) yang sama.
