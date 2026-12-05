# Compiler depuis les sources

Simple Seismic Viewer est un projet Cargo standard (Rust édition 2021).

## Prérequis

- **Chaîne d'outils Rust :** Installez-la via [rustup](https://rustup.rs/) (Rust stable 1.85+ recommandé).
- **Outils de compilation C/C++** (requis par le codec de compression `zfp` dans `zarrs`) :
  - **macOS :** `xcode-select --install` et `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu) :** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows :** Visual Studio Build Tools (charge de travail C++) + `cmake`

## Compiler et exécuter

```bash
cargo build --release --locked
cargo run --release
```

## Commandes de vérification

Exécutez toutes les vérifications avant de soumettre une Pull Request :

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Prévisualiser la documentation en local

La documentation est construite avec **MkDocs Material**. Le script d'aide configure automatiquement un environnement isolé `.venv-docs` et sert le site sur le port `4400` :

```bash
make docs-serve
# ou :
./scripts/serve-docs.sh
```

Pour lancer une vérification stricte de la compilation (échoue en cas de liens cassés ou d'erreurs de navigation) :

```bash
make docs-build
```

## Migration depuis `ViscopuppyViewer`

Si vous utilisiez auparavant d'anciennes versions `ViscopuppyViewer`, Simple Seismic Viewer effectue automatiquement au premier lancement une migration unique et non destructive de `config_v2.txt`, `profiles.json`, du cache disque et des secrets du trousseau système.
