# Journal des modifications

Tous les changements notables visibles par les utilisateurs, les versions et les correctifs sont suivis dans [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) selon [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) et [Semantic Versioning](https://semver.org/).

## Points forts récents (Unreleased)

- **Lecture SEG-Y intelligente :** Détection automatique Big-endian / Little-endian, décodage complet des formats d'échantillons Rev 1 et Rev 2, en-têtes textuels étendus, positions d'octets d'en-tête configurables avec aperçu en direct, bannière d'auto-détection de géométrie en un clic et persistance par fichier / par dossier.
- **Modernisation UI/UX et nouvelle identité :** Renommage en **Simple Seismic Viewer** avec système d'icônes Phosphor unifié, icône d'application personnalisée Stratified Subsurface Slice, états vides épurés et documentation MkDocs Material.
- **SSH/SFTP HPC et stockage cloud :** Centre unifié de Connexions distantes façon VS Code avec `~/.ssh/config` (`ProxyJump`, `ControlMaster`, 2FA), S3 / Yandex Cloud / GCS / HTTPS, stockage des secrets dans le trousseau système et lecture en flux Zarr v2/v3 + MDIO v0/v1 (ZFP inclus).
- **Animation 4D et fusion multicouche :** Curseur d'itérations 4D avec suivi de dossier **En direct**, fusion Rideau glissant / Wiggle sur couleur / Damier / Alpha, et volumes de Différence / Norme calculés à la volée.
