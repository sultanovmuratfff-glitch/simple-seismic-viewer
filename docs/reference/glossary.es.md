# Glosario

Definiciones claras de los términos sísmicos y del visor utilizados a lo largo de esta guía.

**AGC (Control Automático de Ganancia)**
:   Normalización de amplitud mediante ventana deslizante que realza reflexiones profundas débiles para facilitar su visualización junto a arribos someros fuertes.

**Cabecera textual EBCDIC**
:   Bloque de texto legible de 3200 bytes al inicio de un archivo SEG-Y, que suele contener notas de adquisición, historial de procesamiento, proyección y posiciones de bytes.

**CDP (Punto de Profundidad Común) / CMP**
:   Celda de punto medio en la malla del subsuelo; `CDP X` y `CDP Y` almacenan sus coordenadas cartográficas (escaladas por el escalar de coordenadas en el byte 71).

**Corte arbitrario**
:   Corte vertical oblicuo o inclinado a través de un cubo 3D con cualquier acimut y ángulo de buzamiento, sin limitarse a los ejes inline o crossline.

**Corte temporal (Corte Z)**
:   Corte horizontal en vista en planta a través de un cubo sísmico 3D a un tiempo doble de tránsito (ms) o profundidad constante.

**Cortina deslizante**
:   Modo de mezcla de capas con un divisor arrastrable que muestra el Conjunto A en un lado y el Conjunto B en el otro.

**Crossline (Xline)**
:   Sección vertical 2D perpendicular a la dirección principal de adquisición (inline).

**Filtro pasabanda Ormsby**
:   Filtro de frecuencias trapezoidal de fase cero definido por cuatro frecuencias de corte (`f1`–`f2`–`f3`–`f4` Hz) para aislar una banda de frecuencias durante el QC de trazas.

**FWI (Inversión de Onda Completa)**
:   Método iterativo de imagen sísmica que actualiza un modelo de velocidades del subsuelo a lo largo de decenas de iteraciones — frecuentemente inspeccionado como una **Animación 4D**.

**Índice de geometría (`.idx`)**
:   Pequeña tabla de búsqueda en caché creada una sola vez para levantamientos SEG-Y 3D irregulares (con trazas faltantes o contornos no rectangulares) para que las aperturas y cortes posteriores sean instantáneos.

**Inline**
:   Sección vertical 2D paralela a la dirección principal de adquisición.

**MDIO / Zarr**
:   Formatos modernos de almacenamiento sísmico en bloques orientados a la nube que permiten cortes rápidos en los tres ejes (Inline, Crossline y Corte Z) sobre S3, GCS, HTTP o SSH.

**Orden de bytes (Big-endian / Little-endian)**
:   Orden en que se almacenan los números multibyte en un archivo SEG-Y. Los archivos SEG-Y tradicionales son **Big-endian**, mientras que Seismic Unix y algunas exportaciones de PC escriben **Little-endian**. Simple Seismic Viewer lo detecta automáticamente.

**Recorte por percentil asimétrico / simétrico (`Asim. %` / `Sim. %`)**
:   Selección automática del rango de la escala de colores. Usa **Sim. %** (centrado en cero) para amplitudes de reflexión sísmica, y **Asim. %** para propiedades únicamente positivas como velocidad ($V_p$) o impedancia.

**Volumen derivado**
:   Volumen virtual calculado sobre la marcha a partir de dos volúmenes cargados (como `Diferencia (A - B)`, `Abs |A - B|` o `RMS por traza`) sin escribir un archivo nuevo en disco.
