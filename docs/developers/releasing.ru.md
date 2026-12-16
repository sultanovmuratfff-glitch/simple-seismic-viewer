# Чек-лист публикации релиза на GitHub

Во время активной разработки проект использует локальный Gitea. При публичной публикации на GitHub + GitHub Pages выполните следующий чек-лист:

## 1. Создайте публичный репозиторий GitHub

- Создайте `https://github.com/<github-user>/simple-seismic-viewer` (лицензия MIT).
- Добавьте темы репозитория (topics): `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Загрузите изображение **Social Preview** 1280×640 в **Settings → General → Social preview**.

## 2. Обновите 4 расположения URL

1. **`mkdocs.yml`** (верх файла):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: обновите `pub const DOCS_URL` на `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: обновите `repository`, а также добавьте `homepage` и `documentation`.
4. **Ссылки в документации и README**: замените `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` в `README.md`, `docs/get-started/install.md`, `docs/help/support.md` и `docs/developers/changelog.md` на публичный URL GitHub и добавьте бейджи CI / Release / Docs в `README.md`.

## 3. Включите GitHub Pages и опубликуйте первый релиз

- В GitHub **Settings → Pages** установите **Source** в **GitHub Actions** (`.github/workflows/docs.yml` уже настроен для MkDocs Material).
- Отправьте `main` и тег `v0.3.0`, чтобы запустить `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Дополнения для портфолио и академической среды (опционально)

- Добавьте `CITATION.cff` и подключите репозиторий к **Zenodo** для постоянного бейджа DOI.
- Добавьте страницу **Benchmarks** с воспроизводимыми замерами времени до первого инлайна и пикового потребления ОЗУ (локальный SSD vs S3 vs SSH-бастион).
- Запишите 60–90-секундное обзорное видео для README / LinkedIn / резюме.
