# Obtener ayuda e informar de un error

¿Encontraste un error, un archivo SEG-Y que no se abre como esperabas o una funcionalidad que te gustaría ver? Abre una incidencia en el [Issue Tracker](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues).

## Qué incluir en un informe de error

Cuanto más contexto proporciones, más rápido podremos reproducir y corregir el problema:

1. **Sistema operativo y versión** (por ejemplo macOS 15 Apple Silicon, Windows 11, Ubuntu 24.04).
2. **Formato del conjunto de datos y tamaño aproximado** (SEG-Y / Zarr / MDIO, p. ej. `12 GB SEG-Y, 3D`).
3. **Dónde viven los datos** (SSD local, Lustre/NFS, SSH/SFTP, S3, Yandex Cloud, GCS o HTTPS).
4. **Detalles de cabeceras (para problemas de SEG-Y):** Una captura de pantalla de la vista **Cabeceras / Estructura** (mostrando la cabecera binaria, **Geometría y orden de bytes** y las primeras filas de Cabeceras de traza) — sin compartir amplitudes sísmicas propietarias.
5. **Pasos exactos para reproducir** y el mensaje mostrado en la barra de estado inferior.

## Problemas de seguridad

Si descubres una vulnerabilidad de seguridad (por ejemplo relacionada con el manejo de credenciales o el análisis de comandos SSH), sigue las indicaciones de [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md).
