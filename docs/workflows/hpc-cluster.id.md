# Lihat data di klaster HPC tanpa menyalin

Simple Seismic Viewer terhubung langsung ke klaster HPC Anda melalui **SSH / SFTP** dan hanya mengalirkan irisan yang sedang Anda lihat. Anda tidak perlu memasang apa pun di klaster, menyalin terabita data ke laptop, atau berurusan dengan sesi X11 / VNC yang lambat.

![Pusat Koneksi Jarak Jauh](../assets/remote-palette.png)

## 1. Pastikan SSH berfungsi di terminal Anda

Simple Seismic Viewer menggunakan konfigurasi `ssh` standar sistem Anda (`~/.ssh/config`, kunci SSH, jump/bastion host, Kerberos, dan 2FA). **Jika `ssh mycluster` berjalan di terminal Anda, maka ia juga berjalan di Simple Seismic Viewer.**

Jika klaster Anda berada di balik bastion / jump host, tambahkan blok seperti ini ke `~/.ssh/config`:

```sshconfig
Host bastion
    HostName bastion.company.com
    User yourname
    IdentityFile ~/.ssh/id_ed25519

Host mycluster
    HostName login01.internal.cluster
    User yourname
    ProxyJump bastion
    ControlMaster auto
    ControlPath ~/.ssh/cm-%r@%h:%p
    ControlPersist 10m
```

!!! tip "Mengapa `ControlMaster` membantu untuk 2FA"
    Dengan `ControlMaster auto` dan `ControlPersist 10m`, Anda cukup melakukan autentikasi sekali (termasuk token perangkat keras atau 2FA Duo/OTP) di terminal, dan Simple Seismic Viewer akan memakai ulang koneksi SSH aktif tersebut tanpa meminta 2FA lagi.

## 2. Hubungkan dari Simple Seismic Viewer

1. Buka **Koneksi Jarak Jauh**:
   - **macOS:** ++cmd+shift+o++ atau **Berkas → Hubungkan ke Jarak Jauh...**
   - **Windows / Linux:** ++ctrl+shift+o++ atau **Berkas → Hubungkan ke Jarak Jauh...**
   - Atau klik pil **Jarak Jauh (Remote)** di sudut kiri bawah bilah status.
2. Pilih **SSH / HPC**, lalu:
   - Pilih host mana saja yang ditemukan otomatis dari `~/.ssh/config` Anda, **atau**
   - Tempel perintah SSH seperti `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` lalu klik **Urai (Parse)**.
3. Klik **Jelajahi Folder...** untuk menelusuri direktori klaster Anda (misalnya `/lustre/projects/north_sea/`) dan klik **Buka (Open)** pada folder yang berisi data SEG-Y, Zarr, atau MDIO Anda.
4. Secara opsional klik **Simpan Profil (Save Profile)** agar Anda dapat terhubung kembali dalam dua klik lain kali (navigasi profil tersimpan dengan ++up++ / ++down++ lalu tekan ++enter++).

## 3. Apa yang dikirim melalui jaringan

- Membuka kubus SEG-Y reguler 100 GB hanya mentransfer **beberapa kilobita** (header berkas ditambah ~28 probe header kecil untuk menentukan geometri grid).
- Berpindah ke **Inline** baru hanya mentransfer satu irisan 2D tersebut (biasanya **0,5–4 MB**).
- Irisan yang sudah Anda lihat tetap tersimpan di cache memori dan disk lokal, sehingga kembali ke irisan tersebut berlangsung instan tanpa lalu lintas jaringan.
- Saat Anda menggeser atau melompati irisan dengan cepat, permintaan yang sedang berjalan untuk irisan yang terlewati dibatalkan secara otomatis agar antarmuka tetap responsif.

## Jika terjadi masalah

- **SSH terus meminta kata sandi atau prompt 2FA:** Mulai sesi termultipleks di terminal Anda terlebih dahulu (`ssh -MNf mycluster` dengan `ControlMaster auto` di `~/.ssh/config`), atau tambahkan kunci Anda ke `ssh-agent` (`ssh-add ~/.ssh/id_ed25519`).
- **"Permission denied" atau folder kosong:** Pastikan jalur jarak jauh ada dan Anda memiliki izin baca (`ls -la /lustre/your/path` melalui `ssh mycluster`).
- **SEG-Y tidak reguler berukuran besar terbuka sebagai fallback 2D:** Melalui SSH, penampil sengaja menghindari pemindaian jutaan header trace saat dibuka. Klik **Alat → Cache & Penyimpanan... → Bangun .idx** jika Anda ingin membangun indeks 3D sekali saja (akan disimpan di cache lokal).
- **Irisan waktu (Time Slice) lebih lambat daripada Inline melalui SSH:** Pada berkas SEG-Y inline-major standar, Inline adalah satu pembacaan berurutan, sedangkan Irisan Waktu membaca satu sampel dari setiap trace. Untuk pengirisan waktu yang cepat melalui jaringan, penyimpanan ber-chunk **Zarr** atau **MDIO** jauh lebih cepat.
