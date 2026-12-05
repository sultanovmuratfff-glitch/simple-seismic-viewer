# Contribuer et rédiger la documentation

Les contributions — corrections de bugs, améliorations des formats SEG-Y / Zarr, finitions d'interface et mises à jour de documentation — sont les bienvenues.

## Flux de travail code

1. Forkez le dépôt et créez une branche de fonctionnalité depuis `main` :
   ```bash
   git checkout -b feat/my-change
   ```
2. Respectez le formatage standard `rustfmt` et les règles de `.editorconfig`.
3. Gardez le code spécifique à une plateforme derrière `#[cfg(target_os = "...")]` afin que les compilations macOS, Linux et Windows restent vertes.
4. Exécutez toutes les vérifications automatisées avant d'ouvrir une Pull Request :
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **Ne commitez jamais** de gros jeux de données sismiques (`.sgy`, `.segy`, `.zarr`, `.mdio`), de caches `.idx` ou d'identifiants.

## Guide de style de la documentation

Les pages destinées aux utilisateurs (`Démarrer`, `Flux de travail`, `Référence`, `Aide`) sont rédigées **pour des géophysiciens praticiens**, pas pour des ingénieurs logiciels :

- Utilisez la terminologie du domaine (*inline*, *crossline*, *coupe temps*, *étude*, *passe de traitement*, *itération FWI*).
- Gardez les détails internes d'implémentation (`mmap`, `LRU`, `VPIDX001`, `statsV1`, `CancelToken`) dans **Pour les développeurs → Architecture**.
- Chaque page de flux de travail doit répondre à une tâche concrète, montrer le résultat attendu, donner des étapes numérotées et se terminer par **En cas de problème**.
- Vérifiez les liens et la mise en forme localement avant de commiter :
  ```bash
  make docs-build   # exécute mkdocs build --strict
  make docs-serve   # aperçu en direct sur http://127.0.0.1:4400/
  ```
- Régénérez les captures d'écran/GIF à l'aide de véritables jeux de données ouverts (F3 Netherlands / Volve) + 4D synthétique via `./scripts/generate-docs-media.sh` (gardez les GIF ≤ 3 Mo et les PNG ≤ 600 Ko, avec des chemins de dossiers propres dans la barre d'état).
