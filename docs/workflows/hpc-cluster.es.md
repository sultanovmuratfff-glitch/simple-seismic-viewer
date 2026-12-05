# Ver datos en un clúster HPC sin copiar archivos

Simple Seismic Viewer se conecta directamente a tu clúster HPC por **SSH / SFTP** y transmite únicamente los cortes que visualizas. No necesitas instalar nada en el clúster, ni copiar terabytes a tu portátil, ni lidiar con sesiones X11 / VNC lentas.

![Centro de conexiones remotas](../assets/remote-palette.png)

## 1. Comprueba que SSH funciona en tu terminal

Simple Seismic Viewer utiliza la configuración `ssh` habitual de tu sistema (`~/.ssh/config`, claves SSH, hosts bastión/salto, Kerberos y 2FA). **Si `ssh mycluster` funciona en tu terminal, funcionará en Simple Seismic Viewer.**

Si tu clúster está detrás de un host bastión / de salto, añade un bloque como este a `~/.ssh/config`:

```sshconfig
Host bastion
    HostName bastion.company.com
    User yourname
    IdentityFile ~/.ssh/id_ed25519

Host mycluster
    HostName login01.internal.cluster
    User yourname
    ProxyJump bastion
    ControlMaster auto
    ControlPath ~/.ssh/cm-%r@%h:%p
    ControlPersist 10m
```

!!! tip "Por qué `ControlMaster` ayuda con 2FA"
    Con `ControlMaster auto` y `ControlPersist 10m`, te autenticas una sola vez (incluyendo tokens de hardware o 2FA Duo/OTP) en tu terminal, y Simple Seismic Viewer reutiliza esa conexión SSH activa sin volver a pedir 2FA.

## 2. Conéctate desde Simple Seismic Viewer

1. Abre **Conexiones remotas**:
   - **macOS:** ++cmd+shift+o++ o **Archivo → Conectar a remoto...**
   - **Windows / Linux:** ++ctrl+shift+o++ o **Archivo → Conectar a remoto...**
   - O haz clic en el indicador **Remoto** en la esquina inferior izquierda de la barra de estado.
2. Elige **SSH / HPC**, y luego:
   - Selecciona cualquier host descubierto automáticamente desde tu `~/.ssh/config`, **o bien**
   - Pega un comando SSH como `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` y haz clic en **Analizar**.
3. Haz clic en **Explorar carpetas...** para navegar por los directorios de tu clúster (por ejemplo `/lustre/projects/north_sea/`) y haz clic en **Abrir** en la carpeta que contiene tus datos SEG-Y, Zarr o MDIO.
4. Opcionalmente haz clic en **Guardar perfil** para reconectar en dos clics la próxima vez (navega por los perfiles guardados con ++up++ / ++down++ y pulsa ++enter++).

## 3. Qué viaja por la red

- Abrir un cubo SEG-Y regular de 100 GB transfiere solo **unos pocos kilobytes** (la cabecera del archivo más ~28 pequeñas lecturas de cabecera para determinar la geometría de la malla).
- Avanzar a un nuevo **Inline** transfiere únicamente ese corte 2D individual (normalmente **0,5–4 MB**).
- Los cortes que ya visualizaste permanecen en tu caché local de memoria y disco, de modo que retroceder es instantáneo y no genera tráfico de red.
- Cuando desplazas o recorres cortes rápidamente, las solicitudes en curso de los cortes saltados se cancelan automáticamente para que la interfaz siga siendo fluida.

## Si algo sale mal

- **SSH sigue pidiendo contraseña o código 2FA:** Inicia primero una sesión multiplexada en tu terminal (`ssh -MNf mycluster` con `ControlMaster auto` en `~/.ssh/config`), o añade tu clave a `ssh-agent` (`ssh-add ~/.ssh/id_ed25519`).
- **"Permission denied" o carpeta vacía:** Verifica que la ruta remota existe y que tienes permiso de lectura (`ls -la /lustre/your/path` mediante `ssh mycluster`).
- **Un SEG-Y irregular grande se abre en modo 2D:** Por SSH, el visor evita deliberadamente escanear millones de cabeceras de traza al abrir. Haz clic en **Herramientas → Caché y almacenamiento... → Crear .idx** si quieres construir el índice 3D una sola vez (se guardará en la caché local).
- **Los cortes temporales son más lentos que los Inlines por SSH:** En un archivo SEG-Y estándar ordenado por inline, un Inline es una lectura contigua, mientras que un Corte Z lee una muestra de cada traza. Para cortes temporales rápidos en red, el almacenamiento en bloques **Zarr** o **MDIO** es mucho más rápido.
