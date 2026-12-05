# Abrir un SEG-Y y corregir su geometría

Los archivos SEG-Y generados por distintos paquetes de procesamiento o exportaciones de archivo no siempre colocan los números de **Inline** y **Crossline** en las posiciones estándar de bytes Rev 1 (`189` y `193`), y algunas herramientas escriben archivos en formato **Little-endian** en lugar del estándar **Big-endian**.

Simple Seismic Viewer gestiona ambos casos automáticamente — y te ofrece controles con vista previa en vivo cuando un archivo necesita ajuste manual.

![Inspector de cabeceras y estructura](../assets/headers-structure.png)

## 1. Detección automática (la mayoría de los archivos)

Cuando abres una carpeta con archivos SEG-Y:

1. **El orden de bytes se detecta automáticamente** (Big-endian o Little-endian), incluyendo marcadores SEG-Y Rev 2 y comprobaciones de la cabecera binaria. Los archivos Little-endian muestran una etiqueta `LE` en **Objetos del proyecto**.
2. **Primero se comprueban los bytes estándar (`189 / 193`).** Si forman una malla 3D regular, el volumen se abre de inmediato sin avisos.
3. **Si los bytes estándar no forman una malla 3D**, el visor escanea una muestra de cabeceras de traza para ver si otro par de bytes de cabecera forma una malla 3D limpia.
   - Cuando se encuentra una coincidencia fiable, aparece un aviso azul en la parte superior del espacio de trabajo:
     > *`survey.sgy: Inline/crossline not found in standard bytes (189/193). Found a 3D grid using bytes 9 / 21 (est. 651 × 951).`*
   - Haz clic en **Usar estos** para reabrir el cubo de inmediato como volumen 3D, en **Detalles...** para inspeccionar primero los valores, o en **Mantener tal cual** si el archivo es realmente una línea 2D.

## 2. Configurar bytes de cabecera manualmente (con vista previa en vivo)

Si conoces las posiciones exactas de bytes por el informe de procesamiento o la cabecera EBCDIC (o quieres verificarlas):

1. Haz clic en el conjunto de datos en **Objetos del proyecto** y luego haz clic en el icono **Cabeceras / Estructura** (icono de tabla) en la barra izquierda.
2. Expande **Geometría y orden de bytes** debajo de la cabecera textual EBCDIC.
3. Elige **Orden de bytes** (`Auto`, `Big-endian` o `Little-endian`) si hace falta.
4. Introduce el **Byte de inline** y el **Byte de crossline** (base 1) — o haz clic en **Detectar automáticamente** para que el visor busque de nuevo, o en **Estándar (189 / 193)** para restaurar los bytes estándar.
5. Expande **Avanzado (CDP X/Y, escalar, tamaño de entero)** si tu archivo usa `int16` en lugar de `int32`, o almacena **CDP X / CDP Y** o **Escalar de coord.** en posiciones no estándar.
6. Revisa la **vista previa en vivo** justo debajo de los campos:
   - Verde: **Malla 3D regular** con conteos exactos de inline × crossline.
   - Ámbar: **Malla 3D irregular** — el visor creará un pequeño índice de geometría una sola vez y lo guardará en caché en disco.
   - Rojo: **Los valores parecen constantes o incoherentes** — ajusta los números de byte antes de aplicar.
7. Opcionalmente marca **Usar para todos los archivos SEG-Y de esta carpeta** si todos los archivos de la entrega comparten la misma disposición de cabeceras.
8. Haz clic en **Aplicar y reabrir**.

## 3. Cómo se recuerdan los ajustes

Los ajustes se guardan automáticamente por carpeta con la prioridad **archivo → carpeta → automático**:

- Un ajuste aplicado a un único archivo se recuerda solo para ese archivo.
- Marcar **Usar para todos los archivos SEG-Y de esta carpeta** se aplica a todos los archivos SEG-Y de esa carpeta que no tengan su propia configuración individual.
- No existe una configuración global que afecte a otras carpetas no relacionadas, de modo que los levantamientos SEG-Y estándar de otros proyectos nunca se ven alterados.
- Haz clic en **Restablecer a auto / estándar** en cualquier momento para borrar los ajustes personalizados de un archivo.

## 4. Levantamientos irregulares e indexación

Si tu levantamiento 3D tiene trazas faltantes, esquinas vacías o geometría de adquisición no rectangular:

- Los levantamientos pequeños y medianos (hasta 50 000 trazas) se indexan automáticamente al abrirlos.
- Los levantamientos irregulares más grandes se abren de inmediato en modo **Irregular (modo 2D)** para que nunca tengas que esperar en una red lenta o enlace de clúster. Para construir el índice 3D exacto bajo demanda, abre **Herramientas → Caché y almacenamiento...** y haz clic en **Crear .idx** junto al volumen. El índice se guarda en tu caché local en disco para que la próxima vez el levantamiento se abra al instante.

## Si algo sale mal

- **La sección se ve desordenada o en diagonal:** Puede que Inline y Crossline estén intercambiados, o que uno de ellos sea un campo de 2 bytes (`int16`) en lugar de 4 bytes (`int32`). Abre **Geometría y orden de bytes → Avanzado** e inspecciona las primeras 6 filas en la tabla de vista previa en vivo.
- **Las amplitudes de las trazas parecen ruido aleatorio o picos enormes (`1e+38`):** Probablemente el archivo es **Little-endian** (o el código de formato de muestra en la cabecera binaria es incorrecto). Prueba a cambiar **Orden de bytes** entre **Big-endian** y **Little-endian** en **Geometría y orden de bytes**.
- **Mi levantamiento tiene múltiples offsets por celda Inline/Crossline (pre-apilado / 5D):** Abre **Filtros de cabecera** en **Objetos de la ventana** (o en **Cabeceras / Estructura**) para filtrar por `Offset`, `CDP` o cualquier byte personalizado, o cambia el manejo de duplicados a **Apilamiento medio**.
