# Compilar desde el código fuente

Simple Seismic Viewer es un espacio de trabajo estándar de Cargo (Rust edición 2021).

## Requisitos previos

- **Cadena de herramientas Rust:** Instalar mediante [rustup](https://rustup.rs/) (se recomienda Rust estable 1.85+).
- **Herramientas de compilación C/C++** (necesarias para el códec de compresión `zfp` dentro de `zarrs`):
  - **macOS:** `xcode-select --install` y `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (carga de trabajo C++) + `cmake`

## Compilar y ejecutar

```bash
cargo build --release --locked
cargo run --release
```

## Comandos de verificación

Ejecuta todas las comprobaciones antes de enviar una Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Previsualizar la documentación localmente

La documentación se genera con **MkDocs Material**. El script auxiliar configura automáticamente un entorno `.venv-docs` aislado y sirve el sitio en el puerto `4400`:

```bash
make docs-serve
# o:
./scripts/serve-docs.sh
```

Para ejecutar una comprobación estricta de compilación (falla ante enlaces rotos o errores de navegación):

```bash
make docs-build
```

## Migración desde `ViscopuppyViewer`

Si ejecutaste anteriormente compilaciones heredadas de `ViscopuppyViewer`, Simple Seismic Viewer realiza automáticamente una migración única y no destructiva de `config_v2.txt`, `profiles.json`, la caché en disco y los secretos del llavero del sistema operativo en el primer inicio.
