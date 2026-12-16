# Чек-лист пубљикације на GitHub

Тој пројект текуче користаје локалны Gitea во врєме активној разработкы. При пубљичној пубљикацији на GitHub + GitHub Pages выполните слєдучи чек-лист:

## 1. Створити пубљичны репозиториј GitHub

- Створите `https://github.com/<github-user>/simple-seismic-viewer` (лицензија MIT).
- Додајте темы репозиторија: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Загрузите изображење **Social Preview** размєром 1280×640 у **Settings → General → Social preview**.

## 2. Обновити 4 мєста с URL

1. **`mkdocs.yml`** (у початку фајла):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: обновите `pub const DOCS_URL` на `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: обновите `repository`, а такоже додајте `homepage` и `documentation`.
4. **Ссыљкы у документацији и README**: замєните `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` у `README.md`, `docs/get-started/install.md`, `docs/help/support.md` и `docs/developers/changelog.md` на пубљичны URL GitHub, и додајте значкы CI / Release / Docs у `README.md`.

## 3. Вкључити GitHub Pages и опубљиковати первы релиз

- У **Settings → Pages** на GitHub задајте **Source** како **GitHub Actions** (`.github/workflows/docs.yml` уже настроен за MkDocs Material).
- Отправите `main` и поставите тег `v0.3.0`, да бы запустити `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Додатково за портфолио и академију (необєзательно)

- Додајте `CITATION.cff` и подкључите репозиториј к **Zenodo** ради постојанога значка DOI.
- Додајте страницу **Benchmarks** с воспроизводимыми числами врємене до первога инлајна и пиковој RAM (локалны SSD против S3 против бастион-хоста SSH).
- Запишите 60–90-секундны видео-обзор за README / LinkedIn / резюме.
