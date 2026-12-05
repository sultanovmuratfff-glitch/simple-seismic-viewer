# Abrir datos desde almacenamiento en la nube

Simple Seismic Viewer transmite levantamientos SEG-Y, Zarr y MDIO directamente desde **Amazon S3**, **Yandex Object Storage**, **MinIO / servidores compatibles con S3**, **Google Cloud Storage** y buckets **HTTPS** — sin descargar conjuntos de datos completos a tu portátil.

Abre **Conexiones remotas** desde **Archivo → Conectar a remoto...** (++cmd+shift+o++ en macOS, ++ctrl+shift+o++ en Windows/Linux) o haz clic en el indicador **Remoto** en la barra de estado inferior izquierda.

![Centro de conexiones remotas](../assets/remote-palette.png)

## Conectar por proveedor

=== "Amazon S3"

    1. Selecciona **S3 / compatible con S3**.
    2. Introduce la ruta de tu bucket, p. ej. `s3://my-seismic-bucket/north_sea/`.
    3. Define **Región** (por ejemplo `eu-west-1` o `us-east-1`). Deja **URL del endpoint** en blanco para AWS S3 estándar.
    4. Credenciales:
       - Deja **Access Key ID** y **Clave secreta** en blanco para usar automáticamente tu `~/.aws/credentials` existente o las variables de entorno (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`), **o bien**
       - Introduce las claves directamente — los secretos se guardan de forma segura en el **llavero del sistema operativo** (macOS Keychain, Windows Credential Manager, Linux Secret Service), nunca en texto plano.
    5. Haz clic en **Explorar carpetas...** para inspeccionar el prefijo del bucket, o haz clic en **Conectar**.

    !!! tip "Política IAM mínima de solo lectura para AWS S3"
        Simple Seismic Viewer solo lee datos y nunca modifica objetos en tu bucket. Concede el alcance mínimo de solo lectura:
        ```json
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": ["s3:ListBucket"],
              "Resource": "arn:aws:s3:::my-seismic-bucket",
              "Condition": { "StringLike": { "s3:prefix": ["north_sea/*"] } }
            },
            {
              "Effect": "Allow",
              "Action": ["s3:GetObject"],
              "Resource": "arn:aws:s3:::my-seismic-bucket/north_sea/*"
            }
          ]
        }
        ```

=== "Yandex Cloud"

    1. Selecciona **S3 / compatible con S3**.
    2. Introduce el URI de tu bucket: `s3://my-bucket/surveys/`.
    3. Configura **URL del endpoint** como `https://storage.yandexcloud.net` y **Región** como `ru-central1`.
    4. Crea una clave de acceso estática para una cuenta de servicio con el rol `storage.viewer` (solo lectura) en la consola de Yandex Cloud e introduce **Access Key ID** y **Clave secreta** (guardadas en el llavero del sistema operativo).
    5. Haz clic en **Explorar carpetas...** o **Conectar**.

=== "MinIO / S3 autohospedado"

    1. Selecciona **S3 / compatible con S3**.
    2. Introduce `s3://my-bucket/prefix/` y el **URL del endpoint** de tu servidor (por ejemplo `http://10.0.0.15:9000` o `https://s3.internal.company.com`).
    3. Las URL de estilo ruta (*path-style*) se seleccionan automáticamente para endpoints por IP/localhost; activa **S3 virtual-hosted** solo si tu servidor usa buckets por subdominio.
    4. Introduce tu clave de acceso y clave secreta, y haz clic en **Conectar**.

=== "Google Cloud Storage (GCS)"

    1. Selecciona **Google Cloud Storage (GCS)**.
    2. Introduce el URI de tu bucket: `gs://my-seismic-bucket/surveys/`.
    3. Autenticación:
       - Deja vacío el campo de cuenta de servicio para usar **Application Default Credentials (ADC)** desde `gcloud auth application-default login`, **o bien**
       - Señala un archivo JSON de clave de cuenta de servicio de solo lectura (`roles/storage.objectViewer`).
    4. Haz clic en **Explorar carpetas...** o **Conectar**.

=== "HTTPS (Público / Prefirmado)"

    1. Selecciona **HTTP(S)**.
    2. Introduce la URL base de un directorio o almacén Zarr/MDIO (p. ej. `https://data.example.org/seismic/f3.zarr/`).
    3. Haz clic en **Conectar**.

## Perfiles guardados y persistencia de espacios de trabajo

- Haz clic en **Guardar perfil** para almacenar una conexión en **Conexiones remotas**. Más adelante podrás reconectar con ++up++ / ++down++ y ++enter++.
- Cada carpeta remota dispone de su propio conjunto guardado de **15 espacios de trabajo**, igual que una carpeta local.

## Si algo sale mal

- **`403 Forbidden` o `AccessDenied`:** Confirma que tu política IAM incluye tanto `ListBucket` (para descubrir archivos en la carpeta) como `GetObject` (para leer cortes).
- **`SignatureDoesNotMatch` en S3 / Yandex Cloud:** Verifica que **Región** coincide con el bucket (`ru-central1` para Yandex Cloud) y que no haya espacios adicionales en la clave secreta.
- **Cortes temporales lentos en SEG-Y en la nube:** SEG-Y almacena las trazas secuencialmente, por lo que un corte temporal requiere leer pequeños rangos a través de muchas trazas. Para exploración interactiva en la nube en los 3 ejes (Inline, Crossline y Corte Z), los almacenes **Zarr** o **MDIO** son significativamente más rápidos.
