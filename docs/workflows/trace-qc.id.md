# QC trace cepat: spektrum, AGC, bandpass & header

Simple Seismic Viewer menyertakan alat QC cepat dan non-destruktif sehingga Anda dapat memeriksa kandungan frekuensi, menguji filter, mengukur waktu tempuh dan jarak, serta memeriksa header trace tanpa meninggalkan penampil.

## 1. Periksa trace 1D dan spektrum frekuensinya

1. Di viewport **2D** mana saja, **klik pada sebuah trace**.
2. Panel **Trace 1D** akan terbuka di samping penampang menampilkan:
   - Bentuk gelombang 1D mentah (amplitudo vs waktu).
   - **Spektrum Amplitudo FFT** dan **Spektrum Fase** (dalam Hz).
3. Tekan ++esc++ (atau klik tombol tutup) untuk menghapus pilihan trace.

## 2. Uji filter AGC dan bandpass Ormsby secara langsung

Filter dijalankan di memori pada data yang ditampilkan — berkas asli Anda tidak pernah diubah:

- **AGC Penampang 2D:** Buka **Objek Jendela (Window Objects)** dan aktifkan **AGC** (dengan panjang jendela dalam ms yang dapat dikonfigurasi) untuk menyeimbangkan reflektor dalam yang lemah terhadap gelombang datang dangkal yang kuat.
- **DSP Trace 1D:** Di dalam jendela **Trace 1D**, aktifkan **RMS AGC**, terapkan **filter Bandpass Ormsby** zero-phase (`f1`–`f2`–`f3`–`f4` Hz), atau uji **resampling**, dan langsung amati bagaimana bentuk gelombang dan spektrum FFT merespons.

## 3. Ukur jarak dan waktu tempuh dengan Penggaris

1. Tekan ++r++ (atau klik **Penggaris / Ruler** di dalam **Objek Jendela**) pada viewport 2D aktif.
2. Klik dua titik pada penampang seismik untuk mengukur:
   - Jarak trace / koordinat horizontal ($\Delta x$, dalam meter atau kaki menggunakan koordinat `CDP X / CDP Y` berskala jika tersedia).
   - Selisih waktu / kedalaman vertikal ($\Delta t$ dalam ms).
   - Kemiringan / kecepatan semu.
3. Tekan ++r++ lagi untuk keluar dari mode penggaris.

## 4. Plot kurva header trace di atas penampang

1. Klik ikon **Plot Header** di bilah alat viewport.
2. Di **Objek Jendela**, pilih header trace yang akan diplot di sepanjang bagian atas penampang 2D:
   - `Offset`, `CDP X`, `CDP Y`, `Elevasi`, `Inline / Xline`, atau `Urutan Trace`.

Ini memudahkan untuk melihat offset yang hilang, lonjakan koordinat, atau anomali statik tepat di atas citra seismik.

## 5. Jelajahi Header EBCDIC, Biner & Trace

Klik ikon **Header / Struktur** (ikon tabel) di rel kiri untuk membuka inspektor lengkap:

![Inspektor Header dan Struktur](../assets/headers-structure.png)

- **Kolom kiri:** Header Teks EBCDIC, pengaturan **Geometri & Urutan Byte**, ringkasan Header Biner, dan **Filter Header** (untuk penyaringan multi-header 5D/pre-stack dan `Rata-rata stack`).
- **Kolom tengah:** Tabel **Header Trace** per halaman di ratusan ribu trace. Ketik nomor trace di `#` untuk melompat langsung ke trace mana saja.
- **Kolom kanan:** Klik baris mana saja di tabel Header Trace untuk memuat dan memeriksa nilai sampel persis trace tersebut sesuai permintaan.
- Seret pembatas vertikal antar kolom untuk mengubah ukurannya.

## Jika terjadi masalah

- **Penggaris menampilkan jumlah trace alih-alih meter:** Header `CDP X / CDP Y` berkas mungkin bernilai nol atau berada di byte non-standar. Periksa **Header / Struktur → Geometri & Urutan Byte → Lanjutan** untuk memverifikasi lokasi penyimpanan `CDP X`, `CDP Y`, dan `Skalar koordinat`.
- **Sumbu frekuensi di FFT terlihat salah:** Periksa **Interval Sampel (µs)** di Header Biner pada **Header / Struktur**.
