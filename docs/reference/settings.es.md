# Ajustes: caché, almacenamiento y red

Abre **Caché y almacenamiento** desde el icono de engranaje en la parte inferior de la barra izquierda, desde **Herramientas → Caché y almacenamiento...**, o haciendo clic en el indicador de caché en la esquina inferior derecha de la barra de estado.

## Caché de memoria y disco

Los cortes vistos recientemente se mantienen en memoria y en disco para que retroceder o reabrir un levantamiento sea instantáneo y evite transferencias de red redundantes.

| Ajuste | Predeterminado | Rango | Qué controla |
| :--- | :---: | :---: | :--- |
| **Límite de caché RAM** | `1 GB` | `64 MB – 8 GB` | Memoria reservada para cortes 2D vistos recientemente. Auméntalo si recorres grandes series 4D o muchas ventanas vinculadas. |
| **Límite de caché en disco** | `10 GB` | `hasta 100 GB` | Espacio en disco local usado para índices de geometría de levantamientos irregulares (`.idx`) y bloques remotos en caché. |
| **Limpiar RAM / Limpiar disco** | — | — | Libera inmediatamente los cortes e índices en caché sin tocar tus archivos sísmicos. |

## Modo de acceso a almacenamiento local

En **Motor de E/S local**, puedes elegir cómo se leen los archivos locales:

- **`Auto`** *(recomendado)* — Elige automáticamente acceso directo rápido a memoria en SSD locales y lecturas por bloques optimizadas para red en unidades de clúster compartidas (Lustre / NFS).
- **`Mmap`** — Ideal para unidades NVMe / SSD locales rápidas.
- **`Pread`** — Cambia a este modo si la navegación se siente lenta en una unidad de red compartida (Lustre, GPFS o NFS).

## Gestión de índices de geometría (`.idx`)

Para levantamientos SEG-Y irregulares grandes (más de 50 000 trazas con celdas faltantes o geometría no rectangular), la ventana **Caché y almacenamiento** lista cada volumen cargado junto con su estado de geometría:

- Haz clic en **Crear .idx** para escanear las cabeceras de traza una sola vez y guardar un índice de geometría compacto en tu caché local en disco.
- Puedes supervisar el progreso y cancelar la indexación en cualquier momento sin congelar la interfaz.
- Una vez construido, al reabrir el mismo levantamiento (incluso por SSH o S3) se usa el índice en caché inmediatamente.

## Dónde se guardan los ajustes y archivos de caché

=== "macOS"

    - **Espacios de trabajo y ajustes de cabeceras SEG-Y:** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **Perfiles remotos guardados (metadatos no secretos):** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **Secretos (claves S3/GCS):** **Llavero (Keychain)** de macOS
    - **Caché en disco e índices `.idx`:** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **Espacios de trabajo y ajustes de cabeceras SEG-Y:** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **Perfiles remotos guardados (metadatos no secretos):** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **Secretos (claves S3/GCS):** **Administrador de credenciales de Windows**
    - **Caché en disco e índices `.idx`:** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **Espacios de trabajo y ajustes de cabeceras SEG-Y:** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **Perfiles remotos guardados (metadatos no secretos):** `~/.config/SimpleSeismicViewer/profiles.json`
    - **Secretos (claves S3/GCS):** **Linux Secret Service** (GNOME Keyring / KWallet)
    - **Caché en disco e índices `.idx`:** `~/.cache/SimpleSeismicViewer/`
