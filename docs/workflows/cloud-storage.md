# Open data from cloud storage

Simple Seismic Viewer streams SEG-Y, Zarr, and MDIO surveys directly from **Amazon S3**, **Yandex Object Storage**, **MinIO / S3-compatible servers**, **Google Cloud Storage**, and **HTTPS** buckets — without downloading full datasets to your laptop.

Open **Remote Connections** via **File → Connect to Remote...** (++cmd+shift+o++ on macOS, ++ctrl+shift+o++ on Windows/Linux) or click the **Remote** pill in the bottom-left status bar.

![Remote Connections Hub](../assets/remote-palette.png)

## Connect by provider

=== "Amazon S3"

    1. Select **S3 / S3-Compatible**.
    2. Enter your bucket path, e.g. `s3://my-seismic-bucket/north_sea/`.
    3. Set **Region** (for example `eu-west-1` or `us-east-1`). Leave **Endpoint** blank for standard AWS S3.
    4. Credentials:
       - Leave **Access Key** and **Secret Key** blank to automatically use your existing `~/.aws/credentials` or environment variables (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`), **or**
       - Enter keys directly — secrets are stored securely in your **OS Keychain** (macOS Keychain, Windows Credential Manager, Linux Secret Service), never in plaintext.
    5. Click **Browse Folders...** to inspect the bucket prefix, or click **Connect**.

    !!! tip "Minimal read-only IAM policy for AWS S3"
        Simple Seismic Viewer only reads data and never modifies objects in your bucket. Grant the smallest read-only scope:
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

    1. Select **S3 / S3-Compatible**.
    2. Enter your bucket URI: `s3://my-bucket/surveys/`.
    3. Set **Endpoint** to `https://storage.yandexcloud.net` and **Region** to `ru-central1`.
    4. Create a static access key for a service account with the `storage.viewer` role (read-only) in the Yandex Cloud console, and enter the **Access Key ID** and **Secret Key** (saved in your OS Keychain).
    5. Click **Browse Folders...** or **Connect**.

=== "MinIO / Self-hosted S3"

    1. Select **S3 / S3-Compatible**.
    2. Enter `s3://my-bucket/prefix/` and your server's **Endpoint** (for example `http://10.0.0.15:9000` or `https://s3.internal.company.com`).
    3. Path-style URLs are selected automatically for IP/localhost endpoints; toggle **Virtual-hosted style** only if your server uses subdomain buckets.
    4. Enter your access key and secret key, then click **Connect**.

=== "Google Cloud Storage (GCS)"

    1. Select **Google Cloud Storage (GCS)**.
    2. Enter your bucket URI: `gs://my-seismic-bucket/surveys/`.
    3. Authentication:
       - Leave the service account field blank to use **Application Default Credentials (ADC)** from `gcloud auth application-default login`, **or**
       - Point to a read-only service account JSON key (`roles/storage.objectViewer`).
    4. Click **Browse Folders...** or **Connect**.

=== "HTTPS (Public / Presigned)"

    1. Select **HTTP(S)**.
    2. Enter the base URL of a directory or Zarr/MDIO store (e.g. `https://data.example.org/seismic/f3.zarr/`).
    3. Click **Connect**.

## Saved profiles & workspace persistence

- Click **Save Profile** to store a connection in **Remote Connections**. You can reconnect later using ++up++ / ++down++ and ++enter++.
- Every remote folder gets its own saved set of **15 workspaces**, just like a local folder.

## If something goes wrong

- **`403 Forbidden` or `AccessDenied`:** Confirm your IAM policy includes both `ListBucket` (to discover files in the folder) and `GetObject` (to read slices).
- **`SignatureDoesNotMatch` on S3 / Yandex Cloud:** Double-check that **Region** matches the bucket (`ru-central1` for Yandex Cloud) and that there are no extra spaces in the secret key.
- **Slow time slices on cloud SEG-Y:** SEG-Y stores traces sequentially, so a time slice requires reading small ranges across many traces. For interactive cloud exploration across all 3 axes (Inline, Crossline, and Time Slice), **Zarr** or **MDIO** stores are significantly faster.
