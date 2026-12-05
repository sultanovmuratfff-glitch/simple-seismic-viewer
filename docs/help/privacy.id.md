# Privasi & keamanan data

Data seismik sering kali bersifat eksklusif dan rahasia. Simple Seismic Viewer dirancang untuk menjaga data Anda tetap aman dan berada di bawah kendali Anda.

## Akses baca-saja ke data seismik Anda

- **Berkas asli Anda tidak pernah diubah.** Simple Seismic Viewer membuka dataset lokal, SSH, S3, GCS, dan HTTP hanya untuk dibaca.
- Setiap perubahan tampilan — skala warna, kliping, AGC, filter bandpass, volume Selisih/Norma turunan, dan bahkan **Terapkan Perubahan Header** di *Header / Struktur* — hanya berada di memori selama sesi Anda dan tidak pernah ditulis kembali ke berkas `.sgy`, Zarr, atau MDIO Anda.

## Tanpa telemetri, tanpa perantara cloud

- Simple Seismic Viewer memiliki **nol analitik, nol telemetri, dan nol panggilan balik di latar belakang**.
- Semua koneksi jarak jauh (SSH/SFTP, S3, Yandex Cloud, GCS, HTTPS) berjalan **langsung** dari komputer Anda ke klaster atau bucket penyimpanan Anda — tidak ada yang diteruskan melalui layanan pihak ketiga mana pun.

## Cara kredensial disimpan

- **SSH:** Menggunakan klien `ssh` sistem standar Anda, `~/.ssh/config`, dan `ssh-agent`. Simple Seismic Viewer tidak pernah menyalin atau menyimpan kunci privat SSH Anda.
- **S3 / Yandex Cloud / GCS:** Metadata koneksi (URI bucket, wilayah, endpoint, nama profil) disimpan di `profiles.json`. **Kunci rahasia dan token tidak pernah ditulis ke berkas teks biasa** — semuanya disimpan di penyimpanan rahasia asli sistem operasi Anda:
  - **macOS:** macOS Keychain
  - **Windows:** Windows Credential Manager
  - **Linux:** Secret Service (GNOME Keyring / KWallet)

## Yang disimpan di cache lokal

- **Cache disk** menyimpan indeks geometri (`.idx`) dan chunk jarak jauh yang baru dibaca agar kunjungan ulang irisan berlangsung instan.
- Jika Anda bekerja di workstation bersama atau perlu menghapus chunk yang di-cache dari survei rahasia, buka **Alat → Cache & Penyimpanan...** dan klik **Kosongkan Cache Disk** (atau hapus direktori cache yang tercantum di [Pengaturan](../reference/settings.md)).
