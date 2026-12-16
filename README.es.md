<p align="center">
  <img src="assets/logo-badge.png" alt="Logotipo de Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <strong>Español</strong> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Abre, explora y compara <strong>levantamientos sísmicos 2D, 3D y 4D</strong> en segundos — en tu portátil, tu clúster HPC o almacenamiento en la nube.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Versiones" /></a>
  <a href="docs/index.es.md"><img src="https://img.shields.io/badge/docs-Gu%C3%ADa%20de%20usuario-0052a4.svg" alt="Documentación" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Plataformas" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Licencia MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Exploración sísmica 3D en Simple Seismic Viewer" width="920" />
</p>

## Por qué Simple Seismic Viewer

Revisar un cubo sísmico no debería implicar:

- **Copiar terabytes desde el clúster** solo para inspeccionar unos pocos inlines o comprobar la geometría de las cabeceras.
- **Lidiar con sesiones VNC / X11 lentas** a través de una VPN para revisar una prueba de migración.
- **Abrir una pesada suite de interpretación** (o escribir un script de Python desechable) solo para comparar dos corridas de procesamiento.

Simple Seismic Viewer es una única aplicación de escritorio ligera que abre levantamientos de más de 100 GB al instante — leyendo únicamente los cortes que estás visualizando, sin modificar tus archivos originales.

## Características destacadas

- **Abre levantamientos masivos al instante:** Explora carpetas de **SEG-Y**, **Zarr** y **MDIO** de inmediato. La detección automática de orden de bytes Big/Little-endian y la autodetección de bytes de geometría con un clic gestionan limpiamente entregas SEG-Y no estándar.
- **Trabaja directamente en clústeres HPC y almacenamiento en la nube:** Conéctate por **SSH** (usando tu `~/.ssh/config` habitual, hosts bastión y 2FA) o abre buckets de **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage** y **HTTPS** con almacenamiento seguro de credenciales en el llavero del sistema operativo.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Centro de conexiones remotas" width="880" />
</p>

- **Compara dos corridas de procesamiento:** Vincula visores lado a lado, mezcla capas con una **Cortina deslizante** arrastrable, **Wiggle sobre Color**, **Alfa** o **Tablero de ajedrez**, o calcula volúmenes instantáneos de **Diferencia (`A − B`)** y **Norma** al vuelo.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Espacio de trabajo de comparación vinculada lado a lado" width="880" />
</p>

- **Observa la evolución 4D y trabajos en vivo en el clúster:** Convierte una secuencia de cubos 3D (actualizaciones de velocidad FWI, iteraciones RTM o campañas 4D) en una fluida **Animación 4D** con escala de colores fija y vigilancia **En vivo** de la carpeta.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="Animación sísmica 4D de 60 iteraciones en vista de corte 3D" width="880" />
</p>

- **Control de calidad (QC) sísmico rápido e inspección de cabeceras:** Haz clic en cualquier traza para ver su **forma de onda 1D**, **espectro FFT**, **AGC** y **filtro pasabanda Ormsby**; mide distancias y tiempos de tránsito con la **Regla**; inspecciona cabeceras EBCDIC/Binaria/de Traza y ajusta **Geometría y orden de bytes** con vista previa en vivo.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Inspector de cabeceras y geometría" width="880" />
</p>

- **15 espacios de trabajo persistentes por carpeta:** Organiza mallas personalizadas `N × M` que se guardan automáticamente para cada carpeta de proyecto local o remota.

## Pruébalo en 5 minutos

1. **Descarga** el paquete para **macOS** (`.dmg`), **Windows** (`.zip`) o **Linux** (`.tar.gz`) desde [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — consulta [Instalación](docs/get-started/install.es.md).
2. **Abre una carpeta de proyecto:** Pulsa `Cmd+O` / `Ctrl+O` para una carpeta local, `Cmd+Shift+O` / `Ctrl+Shift+O` para un clúster SSH o bucket en la nube, o arrastra una carpeta sobre la ventana.
3. **Arrastra un levantamiento a un visor** y recorre Inlines, Crosslines, Cortes temporales o cambia a **3D**.

Sigue la guía paso a paso [Tu primer levantamiento en 5 minutos](docs/get-started/first-survey.es.md).

## Compatible con

- **Formatos sísmicos:** SEG-Y (Big y Little-endian, bytes de cabecera personalizados), Zarr y MDIO — [detalles](docs/reference/formats-segy.es.md)
- **Almacenamiento local y compartido:** discos de portátil, SSD externos, Lustre / NFS
- **Clústeres remotos:** SSH / SFTP directo — [guía](docs/workflows/hpc-cluster.es.md)
- **Almacenamiento en la nube:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [guía](docs/workflows/cloud-storage.es.md)

## Documentación

- [Primeros pasos](docs/get-started/install.es.md) — Instalación, guía de 5 minutos y recorrido por la interfaz
- [Flujos de trabajo](docs/workflows/segy-geometry.es.md) — Corregir bytes de cabecera SEG-Y, HPC SSH, Nube, Comparar corridas, 4D en vivo, QC de trazas
- [Referencia](docs/reference/formats-segy.es.md) — Formatos, bytes SEG-Y, Ajustes, Atajos de teclado y trackpad, Glosario
- [Ayuda](docs/help/troubleshooting.es.md) — Solución de problemas y preguntas frecuentes, Privacidad y seguridad de datos

Previsualiza el sitio completo de documentación localmente en el puerto `4400`:

```bash
make docs-serve
# o: ./scripts/serve-docs.sh
```

## Para desarrolladores

Desarrollado en Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). Consulta [Arquitectura](docs/developers/architecture.es.md), [Compilar desde el código fuente](docs/developers/build-from-source.es.md) y [Contribuir](CONTRIBUTING.md).

## Créditos de datos y Licencia

- Conjuntos de datos sísmicos abiertos utilizados en tutoriales y demostraciones: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) y **Volve** (Equinor y antiguos socios de la licencia Volve, Equinor Open Data Licence).
- Simple Seismic Viewer se distribuye bajo la [Licencia MIT](LICENSE).
