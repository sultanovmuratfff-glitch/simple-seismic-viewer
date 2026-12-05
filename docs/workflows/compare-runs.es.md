# Comparar dos corridas de procesamiento

Tanto si comparas **PSTM frente a PSDM**, revisas **antes y después de la atenuación de ruido**, o inspeccionas un **modelo de velocidades superpuesto a una imagen sísmica**, Simple Seismic Viewer te ofrece tres formas rápidas de comparar conjuntos de datos: paneles vinculados lado a lado, mezcla de capas en un mismo panel y volúmenes de Diferencia / Norma al vuelo.

![Espacio de trabajo de comparación vinculada lado a lado](../assets/compare-runs.png)

## Opción 1 — Vista vinculada lado a lado

1. En la barra superior del espacio de trabajo, configura **`Diseño: 1 × 2`**.
2. Arrastra la Corrida A (por ejemplo `pstm_stack.sgy`) a la Ventana `#1`, y la Corrida B (`psdm_stack.sgy`) a la Ventana `#2`.
3. Haz clic en el botón **Vincular** en la barra superior derecha de ambas ventanas.
4. Ahora avanzar cortes, desplazarse, hacer zoom u orbitar en 3D mueve ambas ventanas al unísono.

## Opción 2 — Superponer y deslizar en una misma ventana

1. Arrastra **tanto** la Corrida A como la Corrida B a la **misma** ventana de visualización.
2. Abre **Objetos de la ventana** (el icono de lista en la parte superior izquierda del visor).
3. Ajusta cada capa de forma independiente — por ejemplo, asigna a un modelo de velocidades una escala secuencial (**Turbo** o **Viridis**) con recorte **Asim. %**, y mantén la imagen sísmica en **Escala de grises** o **Rojo-Blanco-Azul** con recorte **Sim. %**.
4. Elige un modo de **Mezcla de capas**:

| Modo de mezcla | Ideal para |
| :--- | :--- |
| **Cortina deslizante** | Arrastra un divisor vertical u horizontal a través de la sección para comparar directamente antes y después del procesamiento. |
| **Wiggle / Color** | Muestra trazas wiggle sísmicas sobre un atributo en color, modelo de velocidades o cubo de impedancia. |
| **Alfa** | Mezcla suave con transparencia entre dos cubos (ideal para velocidades superpuestas a reflectividad). |
| **Tablero de ajedrez** | Cuadros alternos del Conjunto A y el Conjunto B para comprobar la alineación de reflectores en toda la sección. |
| **Intercalado** | Bloques alternos de trazas de A y B para detectar cambios sutiles de fase o tiempo. |

## Opción 3 — Calcular un volumen instantáneo de Diferencia o Norma

Cuando los cambios sutiles son difíciles de detectar a simple vista, calcula un volumen virtual de diferencia — **no se escribe nada en disco** y cada corte se calcula sobre la marcha:

1. Elige **Herramientas → Diferencia / Norma...**.
2. Selecciona **Objeto A** y **Objeto B** (deben compartir las mismas dimensiones de malla).
3. Elige una métrica:
   - **`Diferencia (A - B)`** — diferencia de amplitud con signo (muestra la señal residual y su polaridad).
   - **`Abs |A - B|`** — magnitud absoluta del cambio.
   - **`L1 por traza`** / **`L2 por traza`** / **`RMS por traza`** — normas de desajuste por traza para un QC cuantitativo rápido.
4. Asigna un nombre al volumen derivado y haz clic en **Crear**. Aparecerá bajo **Derivado** en **Objetos del proyecto** — arrástralo a cualquier visor 2D o 3D igual que un conjunto de datos normal.

!!! tip "Bloquea la escala de colores para comparaciones justas"
    En **Objetos de la ventana**, cambia el recorte de `Sim. %` a **`Manual`** e introduce el mismo rango `[Mín, Máx]` en ambas ventanas (o en el volumen de Diferencia) para que los cambios de amplitud no queden ocultos por el reescalado automático por corte.

## Si algo sale mal

- **"Dimension mismatch" al crear un volumen de Diferencia:** Ambos conjuntos de datos deben tener el mismo número de inlines, crosslines y muestras por traza. Comprueba las dimensiones de cada conjunto en **Cabeceras / Estructura**.
- **Dos capas parecen desalineadas en Cortina deslizante:** Verifica que ambos archivos tengan la misma numeración de inline/crossline y el mismo tiempo inicial (`t0`).
