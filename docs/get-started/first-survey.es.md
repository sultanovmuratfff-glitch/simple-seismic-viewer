# Tu primer levantamiento en 5 minutos

Esta breve guía te lleva desde abrir una carpeta de datos sísmicos hasta recorrer cortes en 2D, rotar un cubo 3D y revisar el espectro de una traza.

## 1. Prepara un levantamiento de muestra

Puedes usar cualquier carpeta de tu equipo que contenga uno o más conjuntos de datos `.sgy` / `.segy`, Zarr o MDIO.

Si no tienes un levantamiento a mano, el levantamiento sísmico 3D abierto **Netherlands Offshore F3 Block** (proporcionado por dGB Earth Sciences / NLOG bajo licencia CC BY-SA) es un conjunto de datos de prueba ideal:

- Descarga el volumen SEG-Y 3D de F3 desde [TerraNubis (F3 Demo)](https://terranubis.com/datainfo/F3-Demo-2023) y colócalo en una carpeta como `~/Seismic/F3_Netherlands/`.

## 2. Abre la carpeta del proyecto

Simple Seismic Viewer trabaja con **carpetas de proyecto** en lugar de archivos individuales aislados — cada conjunto de datos dentro de la carpeta aparece en la barra lateral **Objetos del proyecto**, y los diseños de tus espacios de trabajo se guardan automáticamente por carpeta.

=== "macOS"
    Pulsa ++cmd+o++ o elige **Archivo → Abrir carpeta local...** (o arrastra la carpeta desde Finder sobre la ventana).

=== "Windows"
    Pulsa ++ctrl+o++ o elige **Archivo → Abrir carpeta local...** (o arrastra la carpeta desde el Explorador de archivos sobre la ventana).

=== "Linux"
    Pulsa ++ctrl+o++ o elige **Archivo → Abrir carpeta local...** (o arrastra la carpeta desde tu gestor de archivos sobre la ventana).

![Exploración sísmica 2D](../assets/2d-exploration.png)

## 3. Muestra una sección 2D y recorre los cortes

1. Arrastra tu levantamiento 3D desde **Objetos del proyecto** a la izquierda hacia el visor principal.
2. Usa la barra de herramientas del visor en la parte superior del panel:
   - Cambia entre **Inline**, **Crossline**, **Corte Z** y **Corte arbitrario**.
   - Haz clic en `<` / `>` para avanzar o retroceder entre cortes, o cambia el tamaño del paso junto a las flechas.
   - Activa **1:1** para fijar la relación de aspecto real, o haz clic en el icono de paleta para mostrar la **Barra de colores**.
3. Desplázate arrastrando sobre la sección y haz zoom con la rueda del ratón o pellizcando en el trackpad.

!!! tip "¿Tu cubo se ve desordenado o se abrió como una línea 2D?"
    Algunas exportaciones SEG-Y guardan los números de inline y crossline en bytes de cabecera no estándar. Si Simple Seismic Viewer detecta una malla 3D en otra posición de byte, aparece un aviso azul en la parte superior del espacio de trabajo — haz clic en **Usar estos** para corregirlo con un solo clic. Consulta [Abrir un SEG-Y y corregir su geometría](../workflows/segy-geometry.md).

## 4. Cambia a un cubo 3D interactivo

1. Haz clic en el botón **`2D` / `3D`** en la esquina superior derecha de la barra del visor.
2. Arrastra para orbitar el cubo 3D y usa la rueda o el gesto de pellizco para hacer zoom.
3. Abre **Objetos de la ventana** (el icono de lista en la parte superior izquierda del visor) para alternar individualmente los planos **Inline**, **Crossline** y **Z**, activar el modo **Corte 3D** o cortar a lo largo de un **Plano de corte** arbitrario.

![Vista de cubo 3D](../assets/3d-cube.png)

## 5. Inspecciona una traza individual y su espectro

1. Vuelve a **2D** y haz clic en cualquier punto de la sección sísmica.
2. Se abre un panel de **Traza 1D** que muestra la forma de onda exacta en esa ubicación junto con su espectro de **Amplitud y fase FFT**.
3. Prueba a activar **AGC** o ajustar las frecuencias de corte del filtro **Pasabanda (`f1`–`f4`)** para probar un filtro sobre la marcha.
4. Pulsa ++esc++ cuando quieras cerrar el inspector de traza 1D.

## A dónde ir después

- Haz un [Recorrido por la interfaz](interface-tour.md) de 2 minutos para ver dónde está cada control.
- Conéctate a tu clúster en [Ver datos en un clúster HPC](../workflows/hpc-cluster.md).
- Compara dos corridas de procesamiento lado a lado en [Comparar dos corridas de procesamiento](../workflows/compare-runs.md).
