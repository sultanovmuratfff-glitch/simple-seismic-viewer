# Observar iteraciones FWI / RTM en vivo (4D)

Al ejecutar **Inversión de Onda Completa (FWI)**, iteraciones **RTM** o monitoreo de yacimientos **4D time-lapse**, es habitual tener decenas de cubos 3D (`vp_iter_000.sgy`, `vp_iter_001.sgy`, ...) en una carpeta local o de clúster. Simple Seismic Viewer los convierte en una fluida animación 4D — y puede vigilar la carpeta en vivo mientras tu clúster escribe nuevas iteraciones.

![Animación sísmica 4D de 60 iteraciones en vista de corte 3D](../assets/4d-animation.gif)

## 1. Crear una serie de animación 4D

1. Abre la carpeta local o remota que contiene tus cubos de iteraciones (por ejemplo por [SSH en tu clúster HPC](hpc-cluster.md)).
2. Elige **Herramientas → Animación 4D...** para abrir el **Constructor de animaciones 4D**.
3. Dale un nombre a la serie (como `FWI Velocity Updates`), filtra/selecciona tus cubos de iteración en orden y haz clic en **Guardar**.
4. La serie aparece bajo **Animaciones 4D** en **Objetos del proyecto**. Arrástrala a cualquier visor 2D o 3D.

!!! tip "Una nomenclatura consistente ahorra tiempo"
    Los nombres con ceros a la izquierda como `vp_iter_000.sgy`, `vp_iter_001.sgy`, ..., `vp_iter_059.sgy` se ordenan automáticamente en orden numérico exacto.

## 2. Recorrer, reproducir y fijar la escala de colores

Una vez cargada una serie 4D en un visor, el **control deslizante 4D** aparece en la parte inferior del panel:

- Haz clic en **Reproducir / Pausar** o arrastra el control deslizante de fotogramas para recorrer las iteraciones en 2D o 3D (incluido el modo **Corte 3D**).
- Ajusta **FPS** y activa **Bucle** según necesites.
- Activa **Recorte fijo** para mantener la escala de colores fija en todos los fotogramas — así verás la evolución real de velocidad o amplitud en lugar del reescalado automático fotograma a fotograma.
- Coloca dos visores lado a lado (`Diseño: 1 × 2`), activa **Vincular** y observa cómo un Inline 2D y un Corte 3D se animan sincronizados.

## 3. Seguir un trabajo en ejecución en el clúster en modo En vivo

1. Activa **En vivo** en el control deslizante 4D.
2. Cada pocos segundos, Simple Seismic Viewer comprueba la carpeta (local o remota SSH/Nube) en busca de archivos recién escritos o actualizados que coincidan con tu serie y añade automáticamente las nuevas iteraciones a medida que llegan.
3. Como solo se lee el corte visible de cada fotograma, puedes supervisar una corrida FWI de varios terabytes desde tu portátil sin ralentizar el clúster.

## Si algo sale mal

- **El brillo salta de una iteración a la siguiente:** Activa **Recorte fijo** en el control deslizante 4D, o fija un rango **Manual** `[Mín, Máx]` en **Objetos de la ventana**.
- **Las nuevas iteraciones no aparecen en modo En vivo:** Asegúrate de que el trabajo del clúster haya terminado de escribir y cerrar el archivo (los archivos parciales aún en escritura pueden tener cabeceras incompletas hasta vaciarse en disco). Haz clic en el icono de actualización en **Objetos del proyecto** para forzar un reescaneo inmediato.
