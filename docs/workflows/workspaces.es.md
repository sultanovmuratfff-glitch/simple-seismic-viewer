# Organizar espacios de trabajo y vistas vinculadas

Al hacer QC en un levantamiento real, a menudo quieres tener varias vistas abiertas a la vez — un Inline, un Crossline, un Corte Z, un Corte 3D y una malla de comparación. Simple Seismic Viewer te ofrece **15 espacios de trabajo persistentes** para cada carpeta de proyecto.

## 1. Cambiar entre 15 espacios de trabajo independientes

- Haz clic en los números **`1`–`15`** en la barra vertical izquierda de iconos.
- Cada espacio de trabajo tiene su propio punto de color, diseño de malla (`N × M`), conjuntos de datos cargados, escalas de colores, recorte y posiciones de corte.
- Todo se guarda automáticamente **por carpeta** (local o remota). Cuando vuelvas a abrir la carpeta la semana siguiente, los 15 espacios de trabajo regresan exactamente como los dejaste.

## 2. Crear mallas `N × M` personalizadas

1. En la barra superior del espacio de trabajo, define **`Diseño: Filas × Columnas`** (hasta `20 × 20`).
2. Arrastra los bordes entre paneles para dar más espacio a una vista — o ajusta las dimensiones exactas en píxeles **`Vent.: An × Al`** del panel activo.
3. Si tus paneles son más grandes que la pantalla, aparecen barras de desplazamiento automáticamente para que puedas moverte por un gran muro de trabajo.
4. Haz clic en **Ajustar** en cualquier momento para restablecer todos los paneles a proporciones iguales dentro de la ventana.

## 3. Vincular visores para que se muevan juntos

Haz clic en el botón **Vincular** en la barra de herramientas de dos o más visores para sincronizarlos:

- Avanzar **Inline**, **Crossline** o **Corte Z** actualiza todos los paneles vinculados a la vez.
- **Desplazamiento y zoom** permanecen sincronizados en las secciones 2D vinculadas.
- **Órbita y zoom de la cámara 3D** permanecen sincronizados en los cubos 3D vinculados.
- **Reproducción de animaciones 4D** avanza al unísono en los paneles vinculados.

!!! tip "Diseño de QC recomendado de 4 paneles (`2 × 2`)"
    - Arriba-izquierda: **Inline** (2D, Vinculado)
    - Arriba-derecha: **Crossline** (2D, Vinculado)
    - Abajo-izquierda: **Corte Z** (2D, Vinculado)
    - Abajo-derecha: **Corte 3D** (3D, Vinculado)

    ¡Guarda esto en el **Espacio de trabajo 1** y reserva el **Espacio de trabajo 2** como malla de comparación `1 × 2`!
