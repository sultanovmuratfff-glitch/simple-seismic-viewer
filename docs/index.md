---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

<img src="assets/logo-badge.png" alt="Simple Seismic Viewer" width="84" />

# Simple Seismic Viewer

<p class="ssv-tagline">
Open, explore, and compare <strong>2D, 3D, and 4D seismic surveys</strong> in seconds — on your laptop, your HPC cluster, or cloud storage.
</p>

<div class="ssv-hero-actions" markdown>
[Download & Install](get-started/install.md){ .md-button .md-button--primary }
[Your first survey in 5 minutes](get-started/first-survey.md){ .md-button }
</div>

![Simple Seismic Viewer 3D Cube Exploration](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Big data, no waiting**

    ---

    Open 100 GB+ surveys immediately. Only the slice you are looking at is read from disk or network.

    [:octicons-arrow-right-24: Supported formats](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Your cluster and cloud, no copying**

    ---

    Browse surveys directly on your HPC cluster or in cloud storage without downloading terabytes to your laptop.

    [:octicons-arrow-right-24: View data on an HPC cluster](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Compare, animate, and QC in seconds**

    ---

    Swipe between two processing runs, watch FWI/RTM iterations evolve in 4D, and inspect any trace's waveform and spectrum.

    [:octicons-arrow-right-24: Compare two runs](workflows/compare-runs.md)

</div>

## Built for

- **Processing geophysicists** checking migrations, denoising tests, and survey geometry directly on the cluster.
- **Imaging & FWI researchers** watching velocity updates and wavefields evolve across iterations in 4D.
- **Interpreters** doing fast QC of SEG-Y deliveries before loading them into a full interpretation suite.
- **Students & educators** exploring open seismic surveys on macOS, Windows, or Linux.

## Works with

- **Seismic formats:** SEG-Y, Zarr, and MDIO — see [Formats & SEG-Y header bytes](reference/formats-segy.md)
- **Local & shared storage:** laptop drives, external SSDs, and cluster filesystems (Lustre, NFS)
- **Remote clusters:** direct SSH / SFTP access — see [View data on an HPC cluster](workflows/hpc-cluster.md)
- **Cloud storage:** Amazon S3, Yandex Cloud, Google Cloud Storage, and HTTPS — see [Open data from cloud storage](workflows/cloud-storage.md)
