# Control de calidad (QC) rápido de trazas: espectro, AGC, pasabanda y cabeceras

Simple Seismic Viewer incluye herramientas rápidas y no destructivas de control de calidad (QC) para revisar contenido frecuencial, probar filtros, medir tiempos de tránsito y distancias, e inspeccionar cabeceras de traza sin salir del visor.

## 1. Inspeccionar una traza 1D y su espectro de frecuencias

1. En cualquier visor **2D**, **haz clic sobre una traza**.
2. Se abre un panel de **Traza 1D** junto a la sección mostrando:
   - La forma de onda 1D sin procesar (amplitud vs tiempo).
   - El **Espectro de amplitud FFT** y el **Espectro de fase** (en Hz).
3. Pulsa ++esc++ (o haz clic en el botón de cierre) para limpiar la traza seleccionada.

## 2. Probar filtros AGC y pasabanda Ormsby sobre la marcha

Los filtros se ejecutan en memoria sobre los datos mostrados — tus archivos originales nunca se modifican:

- **AGC en sección 2D:** Abre **Objetos de la ventana** y activa **AGC** (con longitud de ventana configurable en ms) para equilibrar reflectores profundos débiles frente a arribos someros fuertes.
- **DSP de traza 1D:** Dentro de la ventana **Traza 1D**, activa **AGC RMS**, aplica un **Filtro pasabanda Ormsby (`f1`–`f2`–`f3`–`f4` Hz)** de fase cero o prueba el **remuestreo**, y observa al instante cómo responden tanto la forma de onda como el espectro FFT.

## 3. Medir distancias y tiempos de tránsito con la Regla

1. Pulsa ++r++ (o haz clic en **Regla** dentro de **Objetos de la ventana**) en un visor 2D activo.
2. Haz clic en dos puntos de la sección sísmica para medir:
   - Distancia horizontal en trazas / coordenadas ($\Delta x$, en metros o pies usando las coordenadas escaladas `CDP X / CDP Y` cuando existen).
   - Diferencia vertical de tiempo / profundidad ($\Delta t$ en ms).
   - Pendiente / velocidad aparente.
3. Pulsa ++r++ de nuevo para salir del modo regla.

## 4. Graficar curvas de cabecera de traza sobre la sección

1. Haz clic en el icono **Gráfico de cabecera** en la barra de herramientas del visor.
2. En **Objetos de la ventana**, elige qué cabecera de traza graficar en la parte superior de la sección 2D:
   - `Offset`, `CDP X`, `CDP Y`, `Elevación`, `Inline / Crossline` o `Sec. traza`.

Esto facilita detectar offsets faltantes, saltos de coordenadas o anomalías estáticas directamente sobre la imagen sísmica.

## 5. Explorar cabeceras EBCDIC, binaria y de traza

Haz clic en el icono **Cabeceras / Estructura** (icono de tabla) en la barra izquierda para abrir el inspector completo:

![Inspector de cabeceras y estructura](../assets/headers-structure.png)

- **Columna izquierda:** Cabecera textual EBCDIC, ajustes de **Geometría y orden de bytes**, resumen de cabecera binaria y **Filtros de cabecera** (para filtrado multi-cabecera 5D/pre-apilado y `Apilamiento medio`).
- **Columna central:** Tabla paginada de **Cabeceras de traza** a lo largo de cientos de miles de trazas. Escribe un número de traza en `#` para saltar directamente a cualquier traza.
- **Columna derecha:** Haz clic en cualquier fila de la tabla de Cabeceras de traza para cargar e inspeccionar bajo demanda los valores exactos de muestra de esa traza.
- Arrastra los divisores verticales entre columnas para redimensionarlas.

## Si algo sale mal

- **La Regla muestra conteo de trazas en lugar de metros:** Es posible que las cabeceras `CDP X / CDP Y` del archivo sean cero o estén en bytes no estándar. Revisa **Cabeceras / Estructura → Geometría y orden de bytes → Avanzado** para verificar dónde se almacenan `CDP X`, `CDP Y` y `Escalar de coord.`.
- **El eje de frecuencias en la FFT se ve incorrecto:** Comprueba **Intervalo de muestreo (µs)** en la cabecera binaria bajo **Cabeceras / Estructura**.
