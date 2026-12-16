# Lista de verificación para publicación en GitHub

Este proyecto utiliza actualmente Gitea local durante el desarrollo activo. Al publicar de forma abierta en GitHub + GitHub Pages, completa la lista siguiente:

## 1. Crear repositorio público en GitHub

- Crea `https://github.com/<github-user>/simple-seismic-viewer` (Licencia MIT).
- Añade temas del repositorio: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Sube una imagen **Social Preview** de 1280×640 en **Settings → General → Social preview**.

## 2. Actualizar las 4 ubicaciones de URL

1. **`mkdocs.yml`** (parte superior del archivo):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: actualiza `pub const DOCS_URL` a `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: actualiza `repository`, y añade `homepage` y `documentation`.
4. **Enlaces en Docs y README**: reemplaza `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` en `README.md`, `docs/get-started/install.md`, `docs/help/support.md` y `docs/developers/changelog.md` por la URL pública de GitHub, y añade insignias de CI / Release / Docs a `README.md`.

## 3. Activar GitHub Pages y publicar la primera versión

- En GitHub **Settings → Pages**, establece **Source** en **GitHub Actions** (`.github/workflows/docs.yml` ya está configurado para MkDocs Material).
- Empuja `main` y crea la etiqueta `v0.3.0` para disparar `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Extras académicos y de portafolio (opcional)

- Añade `CITATION.cff` y conecta el repositorio con **Zenodo** para obtener una insignia DOI permanente.
- Añade una página de **Benchmarks** con cifras reproducibles de tiempo hasta el primer inline y pico de RAM (SSD local frente a S3 frente a bastión SSH).
- Graba un vídeo de demostración de 60–90 segundos para el README / LinkedIn / currículum.
