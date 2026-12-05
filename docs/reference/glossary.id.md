# Glosarium

Definisi sederhana dari istilah seismik dan penampil yang digunakan di seluruh panduan ini.

**AGC (Automatic Gain Control)**
:   Normalisasi amplitudo dengan jendela geser yang memperkuat refleksi dalam yang lemah agar lebih mudah dilihat bersama gelombang datang dangkal yang kuat.

**Irisan Bebas (Arbitrary Cut)**
:   Irisan vertikal miring atau bersudut yang memotong kubus 3D pada azimut dan sudut kemiringan apa saja, tidak terbatas pada sumbu inline atau crossline.

**Kliping Persentil Asimetris / Simetris (`Asim %` / `Sim %`)**
:   Pemilihan rentang skala warna otomatis. Gunakan **Sim %** (terpusat di nol) untuk amplitudo refleksi seismik, dan **Asim %** untuk properti bernilai positif saja seperti kecepatan ($V_p$) atau impedansi.

**Urutan Byte (Big-endian / Little-endian)**
:   Urutan penyimpanan angka multi-byte di dalam berkas SEG-Y. Berkas SEG-Y tradisional menggunakan **Big-endian**, sedangkan Seismic Unix dan beberapa ekspor PC menulis **Little-endian**. Simple Seismic Viewer mendeteksinya secara otomatis.

**CDP (Common Depth Point) / CMP**
:   Bin titik tengah pada grid bawah permukaan; `CDP X` dan `CDP Y` menyimpan koordinat petanya (diskalakan oleh skalar koordinat pada byte 71).

**Crossline (Xline)**
:   Penampang vertikal 2D yang tegak lurus terhadap arah akuisisi utama (inline).

**Volume Turunan (Derived Volume)**
:   Volume virtual yang dihitung seketika dari dua volume yang dimuat (seperti `Mentah A - B`, `Absolut |A - B|`, atau `RMS` per trace) tanpa menulis berkas baru ke disk.

**Header Teks EBCDIC**
:   Blok teks 3200-byte yang dapat dibaca manusia di awal berkas SEG-Y, biasanya berisi catatan akuisisi, riwayat pemrosesan, proyeksi, dan lokasi byte.

**FWI (Full Waveform Inversion)**
:   Metode pencitraan seismik iteratif yang memperbarui model kecepatan bawah permukaan melintasi puluhan iterasi — sering diamati sebagai **Animasi 4D**.

**Indeks Geometri (`.idx`)**
:   Tabel pencarian kecil yang di-cache dan dibuat sekali untuk survei SEG-Y 3D tidak reguler (survei dengan trace hilang atau batas non-persegi panjang) agar pembukaan dan pengirisan berikutnya berlangsung instan.

**Inline**
:   Penampang vertikal 2D yang sejajar dengan arah akuisisi utama.

**MDIO / Zarr**
:   Format penyimpanan seismik modern ber-chunk dan cloud-native yang memungkinkan pengirisan cepat sepanjang ketiga sumbu (Inline, Crossline, dan Irisan Waktu) melalui S3, GCS, HTTP, atau SSH.

**Filter Bandpass Ormsby**
:   Filter frekuensi trapesium zero-phase yang didefinisikan oleh empat frekuensi sudut (`f1`–`f2`–`f3`–`f4` Hz) untuk mengisolasi pita frekuensi selama QC trace.

**Tirai Geser (Swipe Curtain)**
:   Mode pencampuran lapisan dengan pembatas yang dapat diseret untuk menampilkan Dataset A di satu sisi dan Dataset B di sisi lainnya.

**Irisan Waktu (Time Slice / Irisan Z)**
:   Irisan peta horizontal melintasi kubus seismik 3D pada waktu tempuh dua arah (ms) atau kedalaman yang konstan.
