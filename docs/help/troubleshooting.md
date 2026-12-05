# Troubleshooting & FAQ

Answers to the most common questions when opening SEG-Y files, connecting to HPC clusters, or reading cloud buckets.

## Opening files & SEG-Y geometry

### My 3D SEG-Y opened as a 2D line or looks scrambled
Most often, your file stores **Inline** and **Crossline** numbers outside the standard Rev 1 bytes (`189` and `193`):

1. Check for the blue auto-detect banner at the top of the workspace — if it appears, click **Use these**.
2. Otherwise open **Headers / Structure → Geometry & Byte Order**, click **Detect automatically**, or enter the byte numbers from your EBCDIC header / processing report and check the live preview before clicking **Apply & Reopen**.
3. If your file uses 2-byte (`int16`) inline/crossline headers, expand **Advanced** and switch the type from `int32` to `int16`.

See [Open a SEG-Y and fix its geometry](../workflows/segy-geometry.md).

### The seismic image looks like random static or huge amplitudes (`1e+38`)
The file is almost certainly **Little-endian** (or has an unusual sample format). Open **Headers / Structure → Geometry & Byte Order** and switch **Byte order** between **Big-endian** and **Little-endian**.

### Opening a large irregular SEG-Y shows "Irregular (2D fallback)"
To keep opening instant over SSH and cloud links, Simple Seismic Viewer only auto-indexes irregular surveys up to 50,000 traces. For larger irregular cubes, open **Tools → Cache & Storage...** and click **Build .idx** next to the volume. The index is built once and cached locally on disk.

### Why is the `3D` toggle unavailable for my dataset?
2D seismic lines and single CDP gathers only have one inline (`nx = 1`), so they are displayed in 2D mode. If your file is actually a 3D cube, check **Geometry & Byte Order** (see above).

### Can I open a single SEG-Y file without a folder?
Simple Seismic Viewer opens **project folders** so it can save your 15 workspaces, 4D series, and per-file header settings cleanly. Put your file (or a symbolic link to it) in a folder and open or drag that folder onto the window.

---

## HPC SSH & Cloud storage

### SSH keeps prompting for my password or 2FA code
Enable SSH multiplexing (`ControlMaster auto` + `ControlPersist 10m`) in `~/.ssh/config` and open one terminal session (`ssh -MNf mycluster`) before connecting from Simple Seismic Viewer. See [View data on an HPC cluster](../workflows/hpc-cluster.md).

### S3 / Yandex Cloud returns `403 Forbidden` or `AccessDenied`
Your credentials need both **`s3:ListBucket`** (to list the folder) and **`s3:GetObject`** (to stream slices). See the minimal read-only IAM policy in [Open data from cloud storage](../workflows/cloud-storage.md).

### S3 returns `SignatureDoesNotMatch`
Verify that **Region** matches your bucket (`ru-central1` for Yandex Object Storage) and that there are no leading/trailing spaces in your Access Key or Secret Key.

### Google Cloud Storage says credentials not found
Either run `gcloud auth application-default login` on your machine so Application Default Credentials (ADC) are available, or point the GCS profile to a read-only service account JSON key.

### Browsing local files on Lustre / NFS feels sluggish
Open **Tools → Cache & Storage...** and switch **Local I/O Backend** from `Auto` to **`Pread`**.

---

## Installation & performance

### macOS says "Simple Seismic Viewer cannot be opened because the developer cannot be verified"
Right-click **Simple Seismic Viewer.app** in Applications → **Open** → **Open**, or run `xattr -cr "/Applications/Simple Seismic Viewer.app"` once in Terminal. See [Install](../get-started/install.md).

### The viewer is using too much RAM or disk space
Open **Tools → Cache & Storage...** (or click the cache readout in the bottom-right status bar) to lower the **RAM Cache** or **Disk Cache** limits, or click **Clear RAM / Disk Cache**.
