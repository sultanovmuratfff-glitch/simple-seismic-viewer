# Recorrido por la interfaz

Simple Seismic Viewer está organizado en cinco áreas limpias para que puedas mantener múltiples vistas, cabeceras y conexiones remotas a mano sin saturación visual.

![Espacio de trabajo de Simple Seismic Viewer](../assets/2d-exploration.png)

## 1. Barra vertical izquierda de iconos

La franja estrecha del extremo izquierdo permite cambiar de contexto con un clic:

- **Espacios de trabajo `1`–`15`**: Quince espacios de trabajo independientes codificados por color que se recuerdan automáticamente para cada carpeta de proyecto. Usa el Espacio 1 para recorrido 3D general, el Espacio 2 para comparaciones de QC, el Espacio 3 para animaciones 4D, etc.
- **Cabeceras / Estructura** *(icono de tabla)*: Cambia el área principal para inspeccionar cabeceras SEG-Y textuales/binarias/de traza, corregir posiciones de bytes de geometría o explorar la jerarquía y atributos de Zarr/MDIO.
- **Mostrar/ocultar Objetos del proyecto** *(icono de barra lateral)*: Muestra u oculta la barra lateral de Objetos del proyecto (++cmd+backslash++ en macOS, ++ctrl+backslash++ en Windows/Linux o ++shift+f11++).
- **Ajustes** *(icono de engranaje abajo)*: Abre los ajustes de **Caché, almacenamiento y E/S de red**.

## 2. Barra lateral Objetos del proyecto

Lista todos los conjuntos de datos descubiertos en la carpeta local o remota actual, agrupados en **Animaciones 4D**, **SEG-Y**, **Zarr / MDIO** y volúmenes **Derivados**:

- **Haz clic** en un conjunto de datos para seleccionarlo en la vista **Cabeceras / Estructura**.
- **Arrastra** cualquier conjunto de datos o animación 4D sobre cualquier panel visor para mostrarlo o superponerlo.
- Pequeñas etiquetas junto a un nombre SEG-Y indican ajustes de lectura especiales (por ejemplo `LE` para Little-endian o `9/21` para bytes personalizados de inline/crossline).
- Los enlaces simbólicos dentro de carpetas locales se siguen automáticamente y se marcan con un icono de enlace.

## 3. Barra de espacio de trabajo y malla (`Diseño: N × M`)

En la parte superior del espacio de trabajo:

- Configura cualquier malla **`N × M`** de visores (por ejemplo `1 × 2` para comparación lado a lado o `2 × 2` para Inline / Crossline / Corte Z / 3D).
- Arrastra el divisor entre paneles para redimensionarlos o haz clic en **Ajustar** para restablecer proporciones iguales.
- Activa **Vincular** en visores individuales para sincronizar índices de corte, zoom, desplazamiento, orientación de cámara 3D y reproducción de fotogramas 4D.

## 4. Barra de herramientas del visor y Objetos de la ventana

Cada panel visor tiene su propia barra de cabecera compacta:

- **Objetos de la ventana** *(icono de lista)*: Abre el cajón de controles del panel donde ajustas **Ganancia**, **Recorte** (`Sim. %`, `Asim. %`, `Manual`), **Escala de colores**, **Color / Wiggle / Polaridad**, **Mezcla de capas**, **Filtros de cabecera** y visibilidad de planos del **Cubo 3D**.
- **Eje de corte y selector de paso**: Elige **Inline**, **Crossline**, **Corte Z** o **Corte arbitrario**, avanza con `<` / `>` y define el incremento de paso.
- **Estiramiento y `1:1`**: Ajusta independientemente el estiramiento horizontal (`An:`) y vertical (`Al:`), haz clic en **Restablecer** o bloquea la relación de aspecto real **`1:1`**.
- **Superposiciones**: Alterna **Barra de colores**, **Líneas Z** (líneas de malla), **Gráfico de cabecera** (offset, CDP X, elevación, etc.) y modo **`2D` / `3D`**.

## 5. Barra de estado inferior

- **Izquierda — Indicador Remoto**: Muestra si estás explorando una carpeta local o una ubicación remota SSH/Nube. Haz clic en cualquier momento para abrir **Conexiones remotas** (++cmd+shift+o++ / ++ctrl+shift+o++).
- **Centro — Mensaje de estado**: Informa la última acción o cualquier advertencia (pasa el cursor para leer rutas o mensajes largos).
- **Derecha — Indicador de caché y red**: Rendimiento de red en vivo, transferencias activas y uso de caché en memoria/disco. Haz clic para abrir los ajustes de **Caché y almacenamiento**.
