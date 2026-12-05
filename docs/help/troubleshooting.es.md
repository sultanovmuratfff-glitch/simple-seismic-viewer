# Solución de problemas y preguntas frecuentes

Respuestas a las preguntas más comunes al abrir archivos SEG-Y, conectarse a clústeres HPC o leer buckets en la nube.

## Abrir archivos y geometría SEG-Y

### Mi SEG-Y 3D se abrió como una línea 2D o se ve desordenado
Lo más habitual es que el archivo almacene los números de **Inline** y **Crossline** fuera de los bytes estándar Rev 1 (`189` y `193`):

1. Comprueba si aparece el aviso azul de autodetección en la parte superior del espacio de trabajo — si aparece, haz clic en **Usar estos**.
2. En caso contrario, abre **Cabeceras / Estructura → Geometría y orden de bytes**, haz clic en **Detectar automáticamente**, o introduce los números de byte de tu cabecera EBCDIC / informe de procesamiento y revisa la vista previa en vivo antes de hacer clic en **Aplicar y reabrir**.
3. Si tu archivo usa cabeceras de inline/crossline de 2 bytes (`int16`), expande **Avanzado** y cambia el tipo de `int32` a `int16`.

Consulta [Abrir un SEG-Y y corregir su geometría](../workflows/segy-geometry.md).

### La imagen sísmica parece ruido aleatorio o muestra amplitudes enormes (`1e+38`)
Es casi seguro que el archivo es **Little-endian** (o tiene un formato de muestra inusual). Abre **Cabeceras / Estructura → Geometría y orden de bytes** y cambia **Orden de bytes** entre **Big-endian** y **Little-endian**.

### Al abrir un SEG-Y irregular grande aparece "Irregular (modo 2D)"
Para mantener la apertura instantánea por SSH y enlaces en la nube, Simple Seismic Viewer solo indexa automáticamente levantamientos irregulares de hasta 50 000 trazas. Para cubos irregulares más grandes, abre **Herramientas → Caché y almacenamiento...** y haz clic en **Crear .idx** junto al volumen. El índice se crea una sola vez y se guarda localmente en disco.

### ¿Por qué el botón `3D` no está disponible para mi conjunto de datos?
Las líneas sísmicas 2D y los agrupamientos CDP individuales solo tienen un inline (`nx = 1`), por lo que se muestran en modo 2D. Si tu archivo es realmente un cubo 3D, revisa **Geometría y orden de bytes** (ver arriba).

### ¿Puedo abrir un solo archivo SEG-Y sin una carpeta?
Simple Seismic Viewer abre **carpetas de proyecto** para guardar limpiamente tus 15 espacios de trabajo, series 4D y ajustes de cabeceras por archivo. Coloca tu archivo (o un enlace simbólico a él) en una carpeta y abre o arrastra esa carpeta sobre la ventana.

---

## SSH en HPC y almacenamiento en la nube

### SSH sigue pidiendo mi contraseña o código 2FA
Activa la multiplexación SSH (`ControlMaster auto` + `ControlPersist 10m`) en `~/.ssh/config` y abre una sesión en tu terminal (`ssh -MNf mycluster`) antes de conectar desde Simple Seismic Viewer. Consulta [Ver datos en un clúster HPC](../workflows/hpc-cluster.md).

### S3 / Yandex Cloud devuelve `403 Forbidden` o `AccessDenied`
Tus credenciales necesitan tanto **`s3:ListBucket`** (para listar la carpeta) como **`s3:GetObject`** (para transmitir cortes). Consulta la política IAM mínima de solo lectura en [Abrir datos desde almacenamiento en la nube](../workflows/cloud-storage.md).

### S3 devuelve `SignatureDoesNotMatch`
Verifica que **Región** coincide con tu bucket (`ru-central1` para Yandex Object Storage) y que no haya espacios iniciales ni finales en tu Access Key o Secret Key.

### Google Cloud Storage indica que no se encontraron credenciales
Ejecuta `gcloud auth application-default login` en tu equipo para disponer de Application Default Credentials (ADC), o señala en el perfil GCS un archivo JSON de cuenta de servicio de solo lectura.

### Navegar por archivos locales en Lustre / NFS se siente lento
Abre **Herramientas → Caché y almacenamiento...** y cambia **Motor de E/S local** de `Auto` a **`Pread`**.

---

## Instalación y rendimiento

### macOS dice "No se puede abrir Simple Seismic Viewer porque no se puede verificar el desarrollador"
Haz clic derecho en **Simple Seismic Viewer.app** en Aplicaciones → **Abrir** → **Abrir**, o ejecuta `xattr -cr "/Applications/Simple Seismic Viewer.app"` una vez en Terminal. Consulta [Instalación](../get-started/install.md).

### El visor usa demasiada RAM o espacio en disco
Abre **Herramientas → Caché y almacenamiento...** (o haz clic en el indicador de caché en la esquina inferior derecha de la barra de estado) para reducir los límites de **Límite de RAM** o **Límite de disco**, o haz clic en **Limpiar RAM** / **Limpiar disco**.
