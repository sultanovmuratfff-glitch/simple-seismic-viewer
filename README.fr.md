<p align="center">
  <img src="assets/logo-badge.png" alt="Logo Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <strong>Français</strong> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Ouvrez, explorez et comparez des <strong>études sismiques 2D, 3D et 4D</strong> en quelques secondes — sur votre ordinateur portable, votre cluster HPC ou dans le stockage cloud.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Téléchargements" /></a>
  <a href="docs/index.fr.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="Documentation" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Plateformes" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Licence MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Exploration sismique 3D dans Simple Seismic Viewer" width="920" />
</p>

## Pourquoi Simple Seismic Viewer

Vérifier un cube sismique ne devrait pas impliquer de :

- **Copier des téraoctets depuis le cluster** simplement pour inspecter quelques inlines ou vérifier la géométrie des en-têtes.
- **Subir des sessions VNC / X11 lentes** via un VPN pour regarder un test de migration.
- **Lancer une lourde suite d'interprétation** (ou écrire un script Python jetable) juste pour comparer deux passes de traitement.

Simple Seismic Viewer est une application de bureau unique et légère qui ouvre instantanément des études de plus de 100 Go — en ne lisant que les coupes que vous visualisez, sans jamais modifier vos fichiers d'origine.

## Points forts

- **Ouvrez des études massives immédiatement :** Parcourez directement les dossiers **SEG-Y**, **Zarr** et **MDIO**. La détection automatique Big/Little-endian et l'auto-détection en un clic des octets de géométrie gèrent proprement les livraisons SEG-Y non standard.
- **Travaillez directement sur vos clusters HPC et le cloud :** Connectez-vous via **SSH** (avec votre `~/.ssh/config` habituel, vos hôtes bastions et votre 2FA) ou ouvrez des buckets **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage** et **HTTPS** avec stockage sécurisé des identifiants dans le trousseau du système.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Centre de connexions distantes" width="880" />
</p>

- **Comparez deux passes de traitement :** Liez des fenêtres côte à côte, fusionnez les couches avec un **Rideau glissant** interactif, **Wiggle sur couleur**, **Alpha** ou **Damier**, ou calculez instantanément à la volée des volumes de **Différence (`A − B`)** et de **Norme**.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Espace de travail de comparaison côte à côte liée" width="880" />
</p>

- **Observez l'évolution 4D et les calculs en direct sur cluster :** Transformez une séquence de cubes 3D (mises à jour de vitesse FWI, itérations RTM ou millésimes 4D) en une **Animation 4D** fluide avec échelle de couleurs verrouillée et suivi de dossier **En direct**.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="Animation sismique 4D de 60 itérations en vue Découpe 3D" width="880" />
</p>

- **CQ sismique rapide et inspection des en-têtes :** Cliquez sur n'importe quelle trace pour afficher sa **forme d'onde 1D**, son **spectre FFT**, l'**AGC** et le **filtre passe-bande Ormsby** ; mesurez distances et temps de trajet avec la **Règle** ; inspectez les en-têtes EBCDIC/binaire/trace et ajustez **Géométrie et ordre des octets** avec aperçu en direct.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Inspecteur d'en-têtes et de géométrie" width="880" />
</p>

- **15 espaces de travail persistants par dossier :** Organisez des grilles personnalisées `N × M` enregistrées automatiquement pour chaque dossier de projet local ou distant.

## Essayez-le en 5 minutes

1. **Téléchargez** le paquet pour **macOS** (`.dmg`), **Windows** (`.zip`) ou **Linux** (`.tar.gz`) depuis [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — voir [Installation](docs/get-started/install.fr.md).
2. **Ouvrez un dossier de projet :** Appuyez sur `Cmd+O` / `Ctrl+O` pour un dossier local, `Cmd+Shift+O` / `Ctrl+Shift+O` pour un cluster SSH ou un bucket cloud, ou glissez-déposez un dossier sur la fenêtre.
3. **Glissez une étude dans une fenêtre** et parcourez les Inlines, Crosslines, Coupes temps, ou passez en **3D**.

Suivez le guide pas à pas [Votre première étude en 5 minutes](docs/get-started/first-survey.fr.md).

## Compatibilité

- **Formats sismiques :** SEG-Y (Big & Little-endian, octets d'en-tête personnalisés), Zarr et MDIO — [détails](docs/reference/formats-segy.fr.md)
- **Stockage local et partagé :** disques d'ordinateur portable, SSD externes, Lustre / NFS
- **Clusters distants :** accès direct SSH / SFTP — [guide](docs/workflows/hpc-cluster.fr.md)
- **Stockage cloud :** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [guide](docs/workflows/cloud-storage.fr.md)

## Documentation

- [Démarrer](docs/get-started/install.fr.md) — Installation, prise en main en 5 minutes et visite de l'interface
- [Flux de travail](docs/workflows/segy-geometry.fr.md) — Corriger les octets d'en-tête SEG-Y, SSH HPC, Cloud, Comparaison de passes, 4D en direct, CQ de trace
- [Référence](docs/reference/formats-segy.fr.md) — Formats, octets SEG-Y, Paramètres, Raccourcis clavier et pavé tactile, Glossaire
- [Aide](docs/help/troubleshooting.fr.md) — Dépannage et FAQ, Confidentialité et sécurité des données

Prévisualisez le site de documentation complet en local sur le port `4400` :

```bash
make docs-serve
# ou : ./scripts/serve-docs.sh
```

## Pour les développeurs

Développé en Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). Voir [Architecture](docs/developers/architecture.fr.md), [Compiler depuis les sources](docs/developers/build-from-source.fr.md) et [Contribuer](CONTRIBUTING.md).

## Crédits des données et licence

- Jeux de données sismiques ouverts utilisés dans les tutoriels et démonstrations : **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) et **Volve** (Equinor et anciens partenaires de la licence Volve, Equinor Open Data Licence).
- Simple Seismic Viewer est distribué sous [Licence MIT](LICENSE).
