# Limitaciones conocidas

Simple Seismic Viewer está centrado en la visualización y el QC rápidos, fiables y de solo lectura. Esto es lo que deliberadamente **no** hace hoy:

- **Visor de solo lectura (sin edición/exportación de SEG-Y):** Tus archivos sísmicos originales nunca se modifican en disco. Los cambios en *Cabeceras / Estructura* (`Aplicar cambios de cabecera`), AGC y filtros pasabanda se aplican únicamente en memoria para visualización y QC.
- **Sin picado de horizontes, interpretación de fallas ni visualización de registros de pozo:** Para interpretación estructural completa y flujos de ajuste sísmica-pozo, utiliza un paquete de interpretación dedicado después del QC rápido aquí.
- **Códigos de muestra SEG-Y heredados `4`, `7` y `15`:** No se admiten punto fijo con ganancia (`4`) ni enteros de 24 bits (`7`, `15`). Todos los formatos estándar Rev 1 y Rev 2 (`1`, `2`, `3`, `5`, `6`, `8`, `9`, `10`, `11`, `12`, `16`) son compatibles tanto en Big-endian como en Little-endian.
- **Trazas de longitud variable y cabeceras textuales extendidas variables (`-1`):** Los archivos SEG-Y con longitudes de traza variables (`fixed_length_flag = 0`) o un número no especificado de cabeceras textuales extendidas (`-1` terminado por `((SEG: EndText))`) aún no son compatibles.
- **Velocidad de cortes temporales en SEG-Y remoto:** Como SEG-Y almacena las trazas secuencialmente, leer un Corte Z horizontal por SSH o S3 accede a todas las trazas del cubo. Para cortes temporales interactivos rápidos por red, convierte o almacena los cubos en **Zarr** o **MDIO**.
- **Exportación interactiva a PNG:** Usa la herramienta de captura de pantalla de tu sistema operativo (o la bandera CLI `--screenshot` para flujos automatizados).
