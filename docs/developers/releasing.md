# GitHub release checklist

This project currently uses local Gitea during active development. When publishing publicly to GitHub + GitHub Pages, complete the checklist below:

## 1. Create public GitHub repository

- Create `https://github.com/<github-user>/simple-seismic-viewer` (MIT License).
- Add repository topics: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Upload a 1280×640 **Social Preview** image in **Settings → General → Social preview**.

## 2. Update the 4 URL locations

1. **`mkdocs.yml`** (top of file):
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: update `pub const DOCS_URL` to `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`**: update `repository`, and add `homepage` and `documentation`.
4. **Docs & README links**: replace `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` in `README.md`, `docs/get-started/install.md`, `docs/help/support.md`, and `docs/developers/changelog.md` with the public GitHub URL, and add CI / Release / Docs badges to `README.md`.

## 3. Enable GitHub Pages & publish first release

- In GitHub **Settings → Pages**, set **Source** to **GitHub Actions** (`.github/workflows/docs.yml` is already configured for MkDocs Material).
- Push `main` and tag `v0.3.0` to trigger `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Portfolio & academic extras (optional)

- Add `CITATION.cff` and connect the repository to **Zenodo** for a permanent DOI badge.
- Add a **Benchmarks** page with reproducible time-to-first-inline and peak-RAM numbers (local SSD vs S3 vs SSH bastion).
- Record a 60–90 second walkthrough video for the README / LinkedIn / resume.
