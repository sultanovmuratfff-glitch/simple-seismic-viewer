# Liste de contrôle de publication GitHub

Ce projet utilise actuellement un serveur Gitea local pendant le développement actif. Lors de la publication publique sur GitHub + GitHub Pages, suivez la liste de contrôle ci-dessous :

## 1. Créer le dépôt GitHub public

- Créez `https://github.com/<github-user>/simple-seismic-viewer` (Licence MIT).
- Ajoutez les sujets du dépôt : `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`.
- Téléversez une image **Social Preview** de 1280×640 dans **Settings → General → Social preview**.

## 2. Mettre à jour les 4 emplacements d'URL

1. **`mkdocs.yml`** (en haut du fichier) :
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`** : mettez à jour `pub const DOCS_URL` vers `https://<github-user>.github.io/simple-seismic-viewer/`.
3. **`Cargo.toml`** : mettez à jour `repository`, et ajoutez `homepage` et `documentation`.
4. **Liens dans la doc et le README** : remplacez `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` dans `README.md`, `docs/get-started/install.md`, `docs/help/support.md` et `docs/developers/changelog.md` par l'URL publique GitHub, et ajoutez les badges CI / Release / Docs au `README.md`.

## 3. Activer GitHub Pages et publier la première version

- Dans GitHub **Settings → Pages**, réglez **Source** sur **GitHub Actions** (`.github/workflows/docs.yml` est déjà configuré pour MkDocs Material).
- Poussez `main` et taguez `v0.3.0` pour déclencher `.github/workflows/release.yml` (macOS `.dmg`, Linux `.tar.gz`, Windows `.zip`).

## 4. Compléments portfolio et académiques (facultatif)

- Ajoutez `CITATION.cff` et connectez le dépôt à **Zenodo** pour obtenir un badge DOI permanent.
- Ajoutez une page **Benchmarks** avec des chiffres reproductibles de temps jusqu'à la première inline et de pic RAM (SSD local vs S3 vs bastion SSH).
- Enregistrez une vidéo de présentation de 60 à 90 secondes pour le README / LinkedIn / CV.
