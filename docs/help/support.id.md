# Dapatkan bantuan & laporkan bug

Menemukan bug, berkas SEG-Y yang tidak terbuka sebagaimana mestinya, atau fitur yang ingin Anda lihat? Buka tiket di [Issue Tracker](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues).

## Yang perlu disertakan dalam laporan bug

Semakin banyak konteks yang Anda berikan, semakin cepat kami dapat mereproduksi dan memperbaiki masalah tersebut:

1. **Sistem operasi & versi** (misalnya macOS 15 Apple Silicon, Windows 11, Ubuntu 24.04).
2. **Format dataset & perkiraan ukuran** (SEG-Y / Zarr / MDIO, mis. `12 GB SEG-Y, 3D`).
3. **Lokasi data** (SSD Lokal, Lustre/NFS, SSH/SFTP, S3, Yandex Cloud, GCS, atau HTTPS).
4. **Detail header (untuk masalah SEG-Y):** Tangkapan layar tampilan **Header / Struktur** (menampilkan Header Biner, **Geometri & Urutan Byte**, dan beberapa baris pertama Header Trace) — tanpa membagikan amplitudo seismik yang bersifat rahasia.
5. **Langkah persis untuk mereproduksi** dan pesan yang ditampilkan di bilah status bawah.

## Masalah keamanan

Jika Anda menemukan kerentanan keamanan (misalnya terkait penanganan kredensial atau penguraian perintah SSH), ikuti [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md).
