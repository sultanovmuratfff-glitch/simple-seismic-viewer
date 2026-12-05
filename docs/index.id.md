---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Buka, jelajahi, dan bandingkan <strong>survei seismik 2D, 3D, dan 4D</strong> dalam hitungan detik — di laptop Anda, klaster HPC, atau penyimpanan cloud.
</p>

<div class="ssv-hero-actions" markdown>
[Unduh & Instal](get-started/install.md){ .md-button .md-button--primary }
[Survei pertama Anda dalam 5 menit](get-started/first-survey.md){ .md-button }
</div>

![Eksplorasi Kubus 3D Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Data besar, tanpa menunggu**

    ---

    Buka survei 100 GB+ secara instan. Hanya irisan yang sedang Anda lihat yang dibaca dari disk atau jaringan.

    [:octicons-arrow-right-24: Format yang didukung](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Klaster dan cloud Anda, tanpa menyalin**

    ---

    Jelajahi survei langsung di klaster HPC atau penyimpanan cloud tanpa mengunduh terabita data ke laptop Anda.

    [:octicons-arrow-right-24: Lihat data di klaster HPC](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Bandingkan, animasikan, dan QC dalam hitungan detik**

    ---

    Geser tirai antara dua hasil pemrosesan, pantau evolusi iterasi FWI/RTM dalam 4D, dan periksa gelombang serta spektrum trace mana saja.

    [:octicons-arrow-right-24: Bandingkan dua hasil](workflows/compare-runs.md)

</div>

## Dirancang untuk

- **Geofisikawan pemrosesan** yang memeriksa migrasi, uji denoising, dan geometri survei langsung di klaster.
- **Peneliti pencitraan & FWI** yang memantau pembaruan kecepatan dan medan gelombang berkembang antar iterasi dalam 4D.
- **Interpreter** yang melakukan QC cepat pada kiriman SEG-Y sebelum memuatnya ke perangkat lunak interpretasi penuh.
- **Mahasiswa & pengajar** yang mengeksplorasi survei seismik terbuka di macOS, Windows, atau Linux.

## Kompatibel dengan

- **Format seismik:** SEG-Y, Zarr, dan MDIO — lihat [Format & byte header SEG-Y](reference/formats-segy.md)
- **Penyimpanan lokal & bersama:** drive laptop, SSD eksternal, dan sistem berkas klaster (Lustre, NFS)
- **Klaster jarak jauh:** akses langsung SSH / SFTP — lihat [Lihat data di klaster HPC](workflows/hpc-cluster.md)
- **Penyimpanan cloud:** Amazon S3, Yandex Cloud, Google Cloud Storage, dan HTTPS — lihat [Buka data dari penyimpanan cloud](workflows/cloud-storage.md)
