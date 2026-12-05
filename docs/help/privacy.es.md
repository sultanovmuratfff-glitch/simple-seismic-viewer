# Privacidad y seguridad de datos

Los datos sísmicos suelen ser propietarios y confidenciales. Simple Seismic Viewer está diseñado para mantener tus datos seguros y bajo tu control.

## Acceso de solo lectura a tus datos sísmicos

- **Tus archivos originales nunca se modifican.** Simple Seismic Viewer abre conjuntos de datos locales, SSH, S3, GCS y HTTP estrictamente en modo de lectura.
- Cualquier cambio de visualización — escalas de colores, recorte, AGC, filtros pasabanda, volúmenes derivados de Diferencia/Norma e incluso **Aplicar cambios de cabecera** en *Cabeceras / Estructura* — existe solo en memoria durante tu sesión y nunca se escribe de vuelta en tus archivos `.sgy`, Zarr o MDIO.

## Sin telemetría ni intermediarios en la nube

- Simple Seismic Viewer tiene **cero analítica, cero telemetría y cero comunicaciones en segundo plano**.
- Todas las conexiones remotas (SSH/SFTP, S3, Yandex Cloud, GCS, HTTPS) van **directamente** desde tu equipo a tu clúster o bucket de almacenamiento — nada pasa por ningún servicio de terceros.

## Cómo se almacenan las credenciales

- **SSH:** Usa el cliente `ssh` estándar de tu sistema, `~/.ssh/config` y `ssh-agent`. Simple Seismic Viewer nunca copia ni almacena tus claves privadas SSH.
- **S3 / Yandex Cloud / GCS:** Los metadatos de conexión (URI del bucket, región, endpoint, nombre del perfil) se guardan en `profiles.json`. **Las claves secretas y tokens nunca se escriben en archivos de texto plano** — se almacenan en el almacén nativo de secretos de tu sistema operativo:
  - **macOS:** Llavero (Keychain) de macOS
  - **Windows:** Administrador de credenciales de Windows
  - **Linux:** Secret Service (GNOME Keyring / KWallet)

## Qué se guarda en la caché local

- La **caché en disco** guarda índices de geometría (`.idx`) y bloques remotos leídos recientemente para que volver a visitar cortes sea instantáneo.
- Si trabajas en una estación compartida o necesitas eliminar bloques en caché de un levantamiento confidencial, abre **Herramientas → Caché y almacenamiento...** y haz clic en **Limpiar disco** (o elimina el directorio de caché indicado en [Ajustes](../reference/settings.md)).
