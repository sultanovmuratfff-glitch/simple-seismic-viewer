---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Abre, explora y compara <strong>levantamientos sísmicos 2D, 3D y 4D</strong> en segundos — en tu portátil, tu clúster HPC o almacenamiento en la nube.
</p>

<div class="ssv-hero-actions" markdown>
[Descargar e instalar](get-started/install.md){ .md-button .md-button--primary }
[Tu primer levantamiento en 5 minutos](get-started/first-survey.md){ .md-button }
</div>

![Exploración de cubo 3D en Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Grandes volúmenes, sin esperas**

    ---

    Abre levantamientos de más de 100 GB al instante. Solo se lee del disco o la red el corte que estás visualizando.

    [:octicons-arrow-right-24: Formatos compatibles](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Tu clúster y la nube, sin copiar archivos**

    ---

    Explora levantamientos directamente en tu clúster HPC o en almacenamiento en la nube sin descargar terabytes a tu portátil.

    [:octicons-arrow-right-24: Ver datos en un clúster HPC](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Compara, anima y haz QC en segundos**

    ---

    Desliza entre dos corridas de procesamiento, observa la evolución de iteraciones FWI/RTM en 4D e inspecciona la forma de onda y el espectro de cualquier traza.

    [:octicons-arrow-right-24: Comparar dos corridas](workflows/compare-runs.md)

</div>

## Diseñado para

- **Geofísicos de procesamiento** que revisan migraciones, pruebas de atenuación de ruido y geometría de levantamientos directamente en el clúster.
- **Investigadores de imagen sísmica y FWI** que observan la evolución de actualizaciones de velocidad y campos de onda a lo largo de iteraciones en 4D.
- **Intérpretes** que realizan un control de calidad rápido de entregas SEG-Y antes de cargarlas en una suite completa de interpretación.
- **Estudiantes y docentes** que exploran levantamientos sísmicos abiertos en macOS, Windows o Linux.

## Compatible con

- **Formatos sísmicos:** SEG-Y, Zarr y MDIO — consulta [Formatos y bytes de cabecera SEG-Y](reference/formats-segy.md)
- **Almacenamiento local y compartido:** discos de portátil, SSD externos y sistemas de archivos de clúster (Lustre, NFS)
- **Clústeres remotos:** acceso directo SSH / SFTP — consulta [Ver datos en un clúster HPC](workflows/hpc-cluster.md)
- **Almacenamiento en la nube:** Amazon S3, Yandex Cloud, Google Cloud Storage y HTTPS — consulta [Abrir datos desde almacenamiento en la nube](workflows/cloud-storage.md)
