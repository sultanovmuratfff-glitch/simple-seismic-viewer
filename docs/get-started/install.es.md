# Instalar Simple Seismic Viewer

Simple Seismic Viewer se distribuye como una única aplicación independiente para **macOS**, **Windows** y **Linux** — no requiere entorno Python, ni base de datos, ni instalación del lado del servidor en tu clúster.

Descarga el archivo de la última versión para tu sistema operativo desde la [página de Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Descarga la imagen de disco `.dmg` para tu Mac:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Haz doble clic en el `.dmg` y arrastra **Simple Seismic Viewer.app** a **Aplicaciones**.
    3. Inicia **Simple Seismic Viewer** desde Aplicaciones o Spotlight.

    !!! note "Aviso de Gatekeeper de macOS en el primer inicio"
        Como las compilaciones de lanzamiento aún no están notarizadas por Apple, macOS puede mostrar *"No se puede abrir Simple Seismic Viewer porque no se puede verificar el desarrollador"*.

        Para abrirlo una vez (macOS recordará tu elección después):

        - **Opción A (Finder):** Haz clic derecho en **Simple Seismic Viewer.app** en **Aplicaciones** → **Abrir** → haz clic en **Abrir** en el cuadro de diálogo.
        - **Opción B (Terminal):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Descarga `SimpleSeismicViewer-<version>-windows-x86_64.zip` desde **Releases**.
    2. Haz clic derecho en el archivo `.zip` → **Extraer todo...** y elige cualquier carpeta (por ejemplo `C:\Tools\SimpleSeismicViewer`).
    3. Haz doble clic en `simple-seismic-viewer.exe` para iniciar.

    !!! tip "Windows SmartScreen"
        Si Windows Defender SmartScreen pide confirmación en la primera ejecución, haz clic en **Más información** → **Ejecutar de todas formas**.

=== "Linux"

    1. Descarga `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (o `linux-arm64.tar.gz` para estaciones de trabajo ARM).
    2. Extrae y ejecuta:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. Opcionalmente mueve el binario a tu `PATH`:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Requisitos

- **Sistema operativo:** macOS 12+, Windows 10/11 (64 bits) o cualquier escritorio Linux moderno (X11 o Wayland con OpenGL 3.3+).
- **Memoria:** 4 GB de RAM son más que suficientes — incluso para levantamientos de más de 100 GB, ya que solo se cargan los cortes que estás visualizando.
- **Para acceso a clústeres HPC:** OpenSSH estándar (`ssh`) instalado en tu equipo (ya incluido en macOS, Windows 10/11 y Linux).

## Siguiente paso

¿Listo para abrir tu primer cubo? Sigue [Tu primer levantamiento en 5 minutos](first-survey.md).

!!! info "Compilar desde el código fuente"
    Si prefieres compilar la aplicación tú mismo, consulta [Compilar desde el código fuente](../developers/build-from-source.md).
