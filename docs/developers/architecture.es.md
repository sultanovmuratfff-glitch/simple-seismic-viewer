# Arquitectura: cómo mantener rápidos los grandes volúmenes

Simple Seismic Viewer está escrito en Rust (`edition = 2021`) utilizando `eframe` / `egui` para renderizado en modo inmediato y `tokio` para E/S en segundo plano no bloqueante. Todos los conjuntos de datos — ya sea un cubo local de 50 MB o un levantamiento de 200 GB en Lustre o S3 — fluyen a través de la misma tubería fuera de memoria (*out-of-core*).

## Flujo de datos

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + mapeo de bytes + sondeo O(1) / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Planificación asíncrona y caché de dos niveles"]
        Q["SliceScheduler\n(CancelToken por ranura)"]
        R["Caché LRU en RAM\n(Slice2D decodificado)"]
        D["Caché LRU en disco\n(índices .idx + bloques remotos)"]
    end

    subgraph UI["Interfaz en modo inmediato egui"]
        V2["Visor 2D + Traza 1D / FFT"]
        V3["Cubo 3D y Corte 3D"]
        HD["Cabeceras / Estructura + Vista previa"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Decisiones clave de diseño

### 1. `ByteStore` unificado y lecturas de rangos fusionadas
Toda la E/S de SEG-Y pasa por el trait `ByteStore` (`src/storage.rs`):
- **`LocalMmapStore`**: Acceso mapeado en memoria sin copias (*zero-copy*) para SSD locales.
- **`LocalPreadStore`**: `pread` posicional con fusión automática de rangos (`read_ranges_coalesced`, uniendo huecos cercanos de hasta 64 KB en tramos de ≤ 4 MB) para Lustre/NFS, donde las tormentas de fallos de página de `mmap` degradan el rendimiento.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Basado en Apache `object_store` con soporte para S3/Yandex/MinIO, GCS y HTTP(S), más `NetworkTelemetry` en vivo.
- **`SftpByteStore`** (`src/sftp.rs`): Invoca el binario `ssh -s sftp` del sistema del usuario mediante `openssh-sftp-client`, heredando `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos y 2FA sin reimplementar SSH.

### 2. Motor SEG-Y fuera de memoria (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Detección de orden de bytes y rev2:** Comprueba la constante SEG-Y rev2 (`0x01020304`/`0x04030201` en el desplazamiento binario 96..100), y luego puntúa campos de cabecera binaria, divisibilidad del tamaño de archivo (con Cabeceras Textuales Extendidas en bytes 3505–3506) y coherencia de la primera traza.
- **Sondeo de malla regular en O(1):** Realiza búsqueda binaria de la primera transición inline/crossline y verifica ~28 puntos de sondeo distribuidos por el cubo antes de declarar `RegularInlineMajor` o `RegularXlineMajor`.
- **Descubrimiento automático de bytes de cabecera:** Cuando los bytes estándar `189 / 193` no producen una malla 3D, `detect_geometry_bytes` escanea una combinación compacta de cabeceras de traza consecutivas y espaciadas para puntuar pares candidatos `(inline, crossline)` mientras elimina alias de sub-segmentos `int32`/`int16` y penaliza desplazamientos de coordenadas UTM.
- **Caché `.idx` compacta (`VPIDX001`):** Los levantamientos irregulares almacenan en caché en disco su tabla de búsqueda `(inline, crossline) -> trace_idx`, indexada por `(uri, file_len, mtime, endian + mapping tag)` para que los mapeos personalizados nunca colisionen con índices estándar.

### 3. Zarr y MDIO nativos de la nube (`src/zarr_ooc.rs`)
- Basado en `zarrs` + `zarrs_object_store` con códecs Blosc, Zstd, Gzip y ZFP.
- La apertura priorizando metadatos `statsV1` evita escanear bloques al abrir.
- Transmisión paralela de 48 bloques simultáneos con vista previa progresiva por pasos de bloque en los ejes Inline, Crossline y Corte Z.

### 4. `SliceScheduler` no bloqueante y caché LRU de dos niveles (`src/cache.rs`)
- Cada ranura de visor `(win_id, vol_id, plane_tag)` mantiene un `CancelToken`. Desplazarse a un nuevo corte cancela de inmediato las solicitudes obsoletas en curso para que la interfaz permanezca a 60 FPS incluso sobre enlaces de alta latencia.
- Los búferes `Slice2D` decodificados residen en una caché LRU en RAM con límite de bytes; los bloques remotos y los índices `.idx` persisten en una caché LRU acotada en disco.

### 5. Seguridad e integración con el sistema operativo
- Los secretos se almacenan mediante `keyring` (macOS Keychain, Administrador de credenciales de Windows, Linux Secret Service).
- Barra de menús nativa de macOS (`muda`) y `NSWindow.allowsAutomaticWindowTabbing = false` mediante `objc2-app-kit`.
