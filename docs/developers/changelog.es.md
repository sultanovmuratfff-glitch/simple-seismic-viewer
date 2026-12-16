# Registro de cambios

Todos los cambios notables visibles para el usuario, lanzamientos y correcciones se registran en [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) siguiendo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) y [Semantic Versioning](https://semver.org/).

## Novedades recientes (Sin publicar)

- **Lectura inteligente de SEG-Y:** Detección automática Big-endian / Little-endian, decodificación completa de formatos de muestra Rev 1 y Rev 2, Cabeceras Textuales Extendidas, posiciones de bytes de cabecera configurables con vista previa en vivo, aviso de autodetección de geometría con un clic y persistencia por archivo / por carpeta.
- **Modernización UI/UX y cambio de marca:** Renombrado a **Simple Seismic Viewer** con sistema unificado de iconos Phosphor, icono de aplicación personalizado Stratified Subsurface Slice, estados vacíos limpios y documentación MkDocs Material de una sola fila.
- **SSH/SFTP en HPC y almacenamiento en la nube:** Centro unificado de Conexiones remotas al estilo VS Code con `~/.ssh/config` (`ProxyJump`, `ControlMaster`, 2FA), S3 / Yandex Cloud / GCS / HTTPS, almacenamiento de secretos en el llavero del sistema operativo y transmisión Zarr v2/v3 + MDIO v0/v1 (incluido ZFP).
- **Animación 4D y mezcla multicapa:** Control deslizante de iteraciones 4D con vigilancia de carpeta **En vivo**, mezcla por Cortina deslizante / Wiggle sobre Color / Tablero de ajedrez / Alfa, y volúmenes de Diferencia / Norma al vuelo.
