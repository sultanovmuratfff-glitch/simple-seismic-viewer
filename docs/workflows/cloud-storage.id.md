# Buka data dari penyimpanan cloud

Simple Seismic Viewer mengalirkan survei SEG-Y, Zarr, dan MDIO langsung dari **Amazon S3**, **Yandex Object Storage**, **MinIO / server kompatibel S3**, **Google Cloud Storage**, dan bucket **HTTPS** — tanpa mengunduh seluruh dataset ke laptop Anda.

Buka **Koneksi Jarak Jauh** melalui **Berkas → Hubungkan ke Jarak Jauh...** (++cmd+shift+o++ di macOS, ++ctrl+shift+o++ di Windows/Linux) atau klik pil **Jarak Jauh (Remote)** di bilah status kiri bawah.

![Pusat Koneksi Jarak Jauh](../assets/remote-palette.png)

## Hubungkan berdasarkan penyedia

=== "Amazon S3"

    1. Pilih **S3 / Kompatibel S3**.
    2. Masukkan jalur bucket Anda, misalnya `s3://my-seismic-bucket/north_sea/`.
    3. Atur **Wilayah (Region)** (misalnya `eu-west-1` atau `us-east-1`). Biarkan **Endpoint** kosong untuk AWS S3 standar.
    4. Kredensial:
       - Biarkan **Access Key** dan **Secret Key** kosong untuk otomatis menggunakan `~/.aws/credentials` atau variabel lingkungan Anda (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`), **atau**
       - Masukkan kunci secara langsung — rahasia disimpan dengan aman di **OS Keychain** Anda (macOS Keychain, Windows Credential Manager, Linux Secret Service), tidak pernah dalam teks biasa.
    5. Klik **Jelajahi Folder...** untuk memeriksa prefiks bucket, atau klik **Hubungkan (Connect)**.

    !!! tip "Kebijakan IAM baca-saja minimal untuk AWS S3"
        Simple Seismic Viewer hanya membaca data dan tidak pernah mengubah objek di bucket Anda. Berikan cakupan baca-saja terkecil:
        ```json
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": ["s3:ListBucket"],
              "Resource": "arn:aws:s3:::my-seismic-bucket",
              "Condition": { "StringLike": { "s3:prefix": ["north_sea/*"] } }
            },
            {
              "Effect": "Allow",
              "Action": ["s3:GetObject"],
              "Resource": "arn:aws:s3:::my-seismic-bucket/north_sea/*"
            }
          ]
        }
        ```

=== "Yandex Cloud"

    1. Pilih **S3 / Kompatibel S3**.
    2. Masukkan URI bucket Anda: `s3://my-bucket/surveys/`.
    3. Atur **Endpoint** ke `https://storage.yandexcloud.net` dan **Wilayah (Region)** ke `ru-central1`.
    4. Buat kunci akses statis untuk akun layanan dengan peran `storage.viewer` (hanya baca) di konsol Yandex Cloud, lalu masukkan **Access Key ID** dan **Secret Key** (disimpan di OS Keychain Anda).
    5. Klik **Jelajahi Folder...** atau **Hubungkan (Connect)**.

=== "MinIO / S3 Mandiri"

    1. Pilih **S3 / Kompatibel S3**.
    2. Masukkan `s3://my-bucket/prefix/` dan **Endpoint** server Anda (misalnya `http://10.0.0.15:9000` atau `https://s3.internal.company.com`).
    3. URL bergaya jalur (path-style) dipilih otomatis untuk endpoint IP/localhost; aktifkan **S3 Virtual-hosted** hanya jika server Anda menggunakan bucket subdomain.
    4. Masukkan access key dan secret key Anda, lalu klik **Hubungkan (Connect)**.

=== "Google Cloud Storage (GCS)"

    1. Pilih **Google Cloud Storage (GCS)**.
    2. Masukkan URI bucket Anda: `gs://my-seismic-bucket/surveys/`.
    3. Autentikasi:
       - Biarkan bidang akun layanan kosong untuk menggunakan **Application Default Credentials (ADC)** dari `gcloud auth application-default login`, **atau**
       - Arahkan ke berkas kunci JSON akun layanan baca-saja (`roles/storage.objectViewer`).
    4. Klik **Jelajahi Folder...** atau **Hubungkan (Connect)**.

=== "HTTPS (Publik / Presigned)"

    1. Pilih **HTTP(S)**.
    2. Masukkan URL dasar direktori atau penyimpanan Zarr/MDIO (misalnya `https://data.example.org/seismic/f3.zarr/`).
    3. Klik **Hubungkan (Connect)**.

## Profil tersimpan & persistensi ruang kerja

- Klik **Simpan Profil (Save Profile)** untuk menyimpan koneksi di **Koneksi Jarak Jauh**. Anda dapat terhubung kembali nanti dengan ++up++ / ++down++ dan ++enter++.
- Setiap folder jarak jauh mendapatkan set **15 ruang kerja** tersimpan miliknya sendiri, sama seperti folder lokal.

## Jika terjadi masalah

- **`403 Forbidden` atau `AccessDenied`:** Pastikan kebijakan IAM Anda mencakup `ListBucket` (untuk menemukan berkas di folder) dan `GetObject` (untuk membaca irisan).
- **`SignatureDoesNotMatch` pada S3 / Yandex Cloud:** Periksa kembali apakah **Wilayah (Region)** cocok dengan bucket (`ru-central1` untuk Yandex Cloud) dan tidak ada spasi ekstra pada secret key.
- **Irisan waktu lambat pada SEG-Y cloud:** SEG-Y menyimpan trace secara berurutan, sehingga irisan waktu memerlukan pembacaan rentang kecil di banyak trace. Untuk eksplorasi cloud interaktif di ketiga sumbu (Inline, Crossline, dan Irisan Waktu), penyimpanan **Zarr** atau **MDIO** jauh lebih cepat.
