---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Ouvrez, explorez et comparez des <strong>études sismiques 2D, 3D et 4D</strong> en quelques secondes — sur votre ordinateur portable, votre cluster HPC ou dans le stockage cloud.
</p>

<div class="ssv-hero-actions" markdown>
[Télécharger et installer](get-started/install.md){ .md-button .md-button--primary }
[Votre première étude en 5 minutes](get-started/first-survey.md){ .md-button }
</div>

![Exploration d'un cube 3D dans Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Données massives, sans attente**

    ---

    Ouvrez immédiatement des études de plus de 100 Go. Seule la coupe que vous visualisez est lue depuis le disque ou le réseau.

    [:octicons-arrow-right-24: Formats pris en charge](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Votre cluster et votre cloud, sans copie**

    ---

    Parcourez vos études directement sur votre cluster HPC ou dans le stockage cloud sans télécharger de téraoctets sur votre ordinateur.

    [:octicons-arrow-right-24: Visualiser des données sur un cluster HPC](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Comparez, animez et contrôlez en quelques secondes**

    ---

    Comparez deux passes de traitement par rideau glissant, observez l'évolution des itérations FWI/RTM en 4D et inspectez la forme d'onde et le spectre de n'importe quelle trace.

    [:octicons-arrow-right-24: Comparer deux passes](workflows/compare-runs.md)

</div>

## Conçu pour

- **Géophysiciens de traitement** vérifiant les migrations, tests de débruitage et géométries d'acquisition directement sur le cluster.
- **Chercheurs en imagerie et FWI** suivant l'évolution des mises à jour de vitesse et des champs d'ondes au fil des itérations en 4D.
- **Interprétateurs** effectuant un contrôle qualité rapide des livraisons SEG-Y avant leur chargement dans une suite d'interprétation complète.
- **Étudiants et enseignants** explorant des études sismiques ouvertes sur macOS, Windows ou Linux.

## Compatibilité

- **Formats sismiques :** SEG-Y, Zarr et MDIO — voir [Formats et octets d'en-tête SEG-Y](reference/formats-segy.md)
- **Stockage local et partagé :** disques d'ordinateur portable, SSD externes et systèmes de fichiers de cluster (Lustre, NFS)
- **Clusters distants :** accès direct SSH / SFTP — voir [Visualiser des données sur un cluster HPC](workflows/hpc-cluster.md)
- **Stockage cloud :** Amazon S3, Yandex Cloud, Google Cloud Storage et HTTPS — voir [Ouvrir des données depuis le stockage cloud](workflows/cloud-storage.md)
