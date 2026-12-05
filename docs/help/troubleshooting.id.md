# Pemecahan Masalah & FAQ

Jawaban atas pertanyaan paling umum saat membuka berkas SEG-Y, terhubung ke klaster HPC, atau membaca bucket cloud.

## Membuka berkas & geometri SEG-Y

### SEG-Y 3D saya terbuka sebagai lintasan 2D atau terlihat acak
Sering kali, berkas Anda menyimpan nomor **Inline** dan **Crossline** di luar byte standar Rev 1 (`189` dan `193`):

1. Periksa spanduk biru deteksi otomatis di bagian atas ruang kerja — jika muncul, klik **Gunakan ini (Use these)**.
2. Jika tidak, buka **Header / Struktur → Geometri & Urutan Byte**, klik **Deteksi otomatis**, atau masukkan nomor byte dari header EBCDIC / laporan pemrosesan Anda dan periksa pratinjau langsung sebelum mengklik **Terapkan & Buka Ulang**.
3. Jika berkas Anda menggunakan header inline/crossline 2-byte (`int16`), buka **Lanjutan** dan ubah tipenya dari `int32` ke `int16`.

Lihat [Buka SEG-Y dan perbaiki geometrinya](../workflows/segy-geometry.md).

### Citra seismik terlihat seperti statik acak atau amplitudo sangat besar (`1e+38`)
Berkas hampir pasti menggunakan **Little-endian** (atau memiliki format sampel yang tidak biasa). Buka **Header / Struktur → Geometri & Urutan Byte** dan alihkan **Urutan byte** antara **Big-endian** dan **Little-endian**.

### Membuka SEG-Y tidak reguler besar menampilkan "Tidak reguler (fallback 2D)"
Agar pembukaan tetap instan melalui SSH dan koneksi cloud, Simple Seismic Viewer hanya mengindeks otomatis survei tidak reguler hingga 50.000 trace. Untuk kubus tidak reguler yang lebih besar, buka **Alat → Cache & Penyimpanan...** dan klik **Bangun .idx** di samping volume tersebut. Indeks dibangun sekali dan disimpan di cache disk lokal.

### Mengapa tombol `3D` tidak tersedia untuk dataset saya?
Lintasan seismik 2D dan gather CDP tunggal hanya memiliki satu inline (`nx = 1`), sehingga ditampilkan dalam mode 2D. Jika berkas Anda sebenarnya kubus 3D, periksa **Geometri & Urutan Byte** (lihat di atas).

### Bisakah saya membuka satu berkas SEG-Y tanpa folder?
Simple Seismic Viewer membuka **folder proyek** agar dapat menyimpan 15 ruang kerja, rangkaian 4D, dan pengaturan header per berkas Anda dengan rapi. Letakkan berkas Anda (atau tautan simbolis ke berkas tersebut) di dalam folder lalu buka atau seret folder itu ke jendela.

---

## SSH HPC & Penyimpanan cloud

### SSH terus meminta kata sandi atau kode 2FA saya
Aktifkan multipleksing SSH (`ControlMaster auto` + `ControlPersist 10m`) di `~/.ssh/config` dan buka satu sesi terminal (`ssh -MNf mycluster`) sebelum terhubung dari Simple Seismic Viewer. Lihat [Lihat data di klaster HPC](../workflows/hpc-cluster.md).

### S3 / Yandex Cloud mengembalikan `403 Forbidden` atau `AccessDenied`
Kredensial Anda memerlukan baik **`s3:ListBucket`** (untuk mencantumkan isi folder) maupun **`s3:GetObject`** (untuk mengalirkan irisan). Lihat kebijakan IAM baca-saja minimal di [Buka data dari penyimpanan cloud](../workflows/cloud-storage.md).

### S3 mengembalikan `SignatureDoesNotMatch`
Pastikan **Wilayah (Region)** cocok dengan bucket Anda (`ru-central1` untuk Yandex Object Storage) dan tidak ada spasi di awal/akhir Access Key atau Secret Key Anda.

### Google Cloud Storage mengatakan kredensial tidak ditemukan
Jalankan `gcloud auth application-default login` di komputer Anda agar Application Default Credentials (ADC) tersedia, atau arahkan profil GCS ke berkas kunci JSON akun layanan baca-saja.

### Menjelajahi berkas lokal di Lustre / NFS terasa lambat
Buka **Alat → Cache & Penyimpanan...** dan ubah **Backend I/O Lokal** dari `Auto` ke **`Pread`**.

---

## Instalasi & kinerja

### macOS menampilkan "Simple Seismic Viewer cannot be opened because the developer cannot be verified"
Klik kanan **Simple Seismic Viewer.app** di Applications → **Open** → **Open**, atau jalankan `xattr -cr "/Applications/Simple Seismic Viewer.app"` sekali di Terminal. Lihat [Instalasi](../get-started/install.md).

### Penampil menggunakan terlalu banyak RAM atau ruang disk
Buka **Alat → Cache & Penyimpanan...** (atau klik pembacaan cache di bilah status kanan bawah) untuk menurunkan batas **Cache RAM** atau **Cache Disk**, atau klik **Kosongkan Cache RAM / Disk**.
