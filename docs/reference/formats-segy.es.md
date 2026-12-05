# Formatos compatibles y bytes de cabecera SEG-Y

Simple Seismic Viewer abre grandes levantamientos sin cargar volúmenes completos en RAM — solo los cortes que visualizas se leen desde el disco o la red.

## Formatos sísmicos compatibles

| Formato | Extensiones / Estructura | Qué es compatible |
| :--- | :--- | :--- |
| **SEG-Y** | `.sgy`, `.segy` | Rev 0, Rev 1 y Rev 2; **Big-endian y Little-endian** (autodetectado o manual); líneas 2D, cubos 3D regulares, levantamientos 3D irregulares, filtrado multi-cabecera pre-apilado/5D y `Apilamiento medio`, y cabeceras textuales extendidas. |
| **Zarr** | Directorio `.zarr/` o prefijo remoto | Arreglos N-D en bloques Zarr **v2** y **v3** con compresión **Blosc**, **Zstd**, **Gzip** y **ZFP** en disco local, SSH/SFTP, S3, GCS y HTTPS. |
| **MDIO** | Directorio `.mdio/` o prefijo remoto | Almacenes sísmicos nativos **MDIO v0** y **v1** en disco local, SSH/SFTP, S3, GCS y HTTPS. |
| **Volúmenes derivados** | Virtuales (en memoria) | `Diferencia (A - B)`, `Abs |A - B|`, `L1 por traza`, `L2 por traza` y `RMS por traza` calculados al vuelo por corte — sin escribir nada en disco. |

## Formatos de muestra SEG-Y

Tanto el orden de bytes **Big-endian** como **Little-endian** son compatibles con todos los formatos de muestra siguientes:

| Código de cabecera binaria (bytes 3225–3226) | Formato | Bytes / muestra |
| :---: | :--- | :---: |
| `1` | Punto flotante IBM de 32 bits | 4 |
| `2` | Entero con signo de 32 bits | 4 |
| `3` | Entero con signo de 16 bits | 2 |
| `5` | Punto flotante IEEE de 32 bits | 4 |
| `6` | Punto flotante IEEE de 64 bits (Rev 2) | 8 |
| `8` | Entero con signo de 8 bits | 1 |
| `9` | Entero con signo de 64 bits (Rev 2) | 8 |
| `10` | Entero sin signo de 32 bits (Rev 2) | 4 |
| `11` | Entero sin signo de 16 bits (Rev 2) | 2 |
| `12` | Entero sin signo de 64 bits (Rev 2) | 8 |
| `16` | Entero sin signo de 8 bits (Rev 2) | 1 |

!!! note "Códigos heredados no compatibles"
    El código `4` (punto fijo con ganancia) y los códigos de entero de 24 bits (`7`, `15`) no son compatibles; el visor muestra un mensaje de error claro si un archivo los utiliza.

## Posiciones predeterminadas de bytes de cabecera de traza SEG-Y

Por defecto, Simple Seismic Viewer lee las posiciones estándar de cabecera de traza SEG-Y Rev 1 / Rev 2 (números de byte en base 1 dentro de la cabecera de traza de 240 bytes):

| Campo | Bytes predeterminados (base 1) | Tipo | Uso | ¿Configurable? |
| :--- | :---: | :---: | :--- | :---: |
| **Número de inline** | `189–192` | `int32` | Geometría de malla 3D, etiquetas de eje | Sí (autodetección o manual `int32`/`int16`) |
| **Número de crossline** | `193–196` | `int32` | Geometría de malla 3D, etiquetas de eje | Sí (autodetección o manual `int32`/`int16`) |
| **CDP X** | `181–184` | `int32` | Distancias de regla, Gráfico de cabecera | Sí (en *Avanzado*) |
| **CDP Y** | `185–188` | `int32` | Distancias de regla, Gráfico de cabecera | Sí (en *Avanzado*) |
| **Escalar de coordenadas** | `71–72` | `int16` | Escalado de `CDP X / Y` (`>0` multiplica, `<0` divide) | Sí (en *Avanzado*) |
| **CDP** | `21–24` | `int32` | Agrupaciones 2D, Filtros de cabecera | Fijo (o byte de filtro personalizado) |
| **Offset** | `37–40` | `int32` | Gráfico de cabecera, Filtros de cabecera | Fijo (o byte de filtro personalizado) |
| **Tiempo de retardo de registro (`t0`)** | `109–110` | `int16` | Inicio del eje vertical de tiempo (ms) | Fijo |
| **Muestras por traza** | `115–116` | `int16` | Verificación de orden de bytes | Fijo |
| **Intervalo de muestreo (`dt`)** | `117–118` | `int16` | Paso del eje vertical de tiempo (µs) | Fijo |

Para cambiar los bytes de Inline, Crossline, CDP X/Y o Escalar de coordenadas — o dejar que el visor los detecte automáticamente — consulta [Abrir un SEG-Y y corregir su geometría](../workflows/segy-geometry.md).

## Cabeceras textuales extendidas

Los archivos SEG-Y Rev 1 / Rev 2 que declaran `N > 0` registros de Cabecera Textual Extendida en los bytes de cabecera binaria `3505–3506` se desplazan automáticamente en `N × 3200` bytes para que la lectura de trazas comience exactamente en la primera traza.
