# Format yang didukung dan byte header SEG-Y

Simple Seismic Viewer membuka survei berukuran besar tanpa memuat seluruh volume ke RAM — hanya irisan yang Anda lihat yang dibaca dari disk atau jaringan.

## Format seismik yang didukung

| Format | Ekstensi / Struktur | Yang didukung |
| :--- | :--- | :--- |
| **SEG-Y** | `.sgy`, `.segy` | Rev 0, Rev 1, dan Rev 2; **Big-endian dan Little-endian** (deteksi otomatis atau manual); lintasan 2D, kubus 3D reguler, survei 3D tidak reguler, penyaringan multi-header pre-stack/5D & `Rata-rata stack`, serta Extended Textual File Headers. |
| **Zarr** | Direktori `.zarr/` atau prefiks jarak jauh | Array N-D ber-chunk Zarr **v2** dan **v3** dengan kompresi **Blosc**, **Zstd**, **Gzip**, dan **ZFP** melalui disk lokal, SSH/SFTP, S3, GCS, dan HTTPS. |
| **MDIO** | Direktori `.mdio/` atau prefiks jarak jauh | Penyimpanan seismik **MDIO v0** dan **v1** asli melalui disk lokal, SSH/SFTP, S3, GCS, dan HTTPS. |
| **Volume Turunan** | Virtual (di memori) | `Mentah (A - B)`, `Absolut |A - B|`, `L1 per Trace`, `L2 per Trace`, dan `RMS per Trace` dihitung seketika per irisan — tidak ada yang ditulis ke disk. |

## Format sampel SEG-Y

Baik urutan byte **Big-endian** maupun **Little-endian** didukung untuk semua format sampel di bawah ini:

| Kode header biner (byte 3225–3226) | Format | Byte / sampel |
| :---: | :--- | :---: |
| `1` | Floating point IBM 32-bit | 4 |
| `2` | Integer bertanda 32-bit | 4 |
| `3` | Integer bertanda 16-bit | 2 |
| `5` | Floating point IEEE 32-bit | 4 |
| `6` | Floating point IEEE 64-bit (Rev 2) | 8 |
| `8` | Integer bertanda 8-bit | 1 |
| `9` | Integer bertanda 64-bit (Rev 2) | 8 |
| `10` | Integer tak bertanda 32-bit (Rev 2) | 4 |
| `11` | Integer tak bertanda 16-bit (Rev 2) | 2 |
| `12` | Integer tak bertanda 64-bit (Rev 2) | 8 |
| `16` | Integer tak bertanda 8-bit (Rev 2) | 1 |

!!! note "Kode lawas yang tidak didukung"
    Kode `4` (fixed-point dengan gain) dan kode integer 24-bit (`7`, `15`) tidak didukung; penampil menampilkan pesan kesalahan yang jelas jika suatu berkas menggunakannya.

## Lokasi byte header trace SEG-Y bawaan

Secara bawaan, Simple Seismic Viewer membaca posisi header trace standar SEG-Y Rev 1 / Rev 2 (nomor byte berbasis 1 di dalam header trace 240-byte):

| Bidang | Byte bawaan (berbasis 1) | Tipe | Digunakan untuk | Dapat dikonfigurasi? |
| :--- | :---: | :---: | :--- | :---: |
| **Nomor Inline** | `189–192` | `int32` | Geometri grid 3D, label sumbu | Ya (deteksi otomatis atau manual `int32`/`int16`) |
| **Nomor Crossline** | `193–196` | `int32` | Geometri grid 3D, label sumbu | Ya (deteksi otomatis atau manual `int32`/`int16`) |
| **CDP X** | `181–184` | `int32` | Jarak penggaris, Plot Header | Ya (di *Lanjutan*) |
| **CDP Y** | `185–188` | `int32` | Jarak penggaris, Plot Header | Ya (di *Lanjutan*) |
| **Skalar koordinat** | `71–72` | `int16` | Penskalaan `CDP X / Y` (`>0` kali, `<0` bagi) | Ya (di *Lanjutan*) |
| **CDP** | `21–24` | `int32` | Gather 2D, Filter Header | Tetap (atau byte filter kustom) |
| **Offset** | `37–40` | `int32` | Plot Header, Filter Header | Tetap (atau byte filter kustom) |
| **Waktu tunda rekaman (`t0`)** | `109–110` | `int16` | Awal sumbu waktu vertikal (ms) | Tetap |
| **Sampel per trace** | `115–116` | `int16` | Verifikasi endianness | Tetap |
| **Interval sampel (`dt`)** | `117–118` | `int16` | Langkah sumbu waktu vertikal (µs) | Tetap |

Untuk mengubah byte Inline, Crossline, CDP X/Y, atau Skalar koordinat — atau membiarkan penampil mendeteksinya secara otomatis — lihat [Buka SEG-Y dan perbaiki geometrinya](../workflows/segy-geometry.md).

## Extended Textual File Headers

Berkas SEG-Y Rev 1 / Rev 2 yang mendeklarasikan `N > 0` rekaman Extended Textual File Header pada byte header biner `3505–3506` otomatis digeser sebesar `N × 3200` byte sehingga pembacaan trace dimulai tepat pada trace pertama.
