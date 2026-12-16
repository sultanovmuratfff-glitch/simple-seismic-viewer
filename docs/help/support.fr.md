# Obtenir de l'aide et signaler un bug

Vous avez trouvé un bug, un fichier SEG-Y qui ne s'ouvre pas comme prévu ou une fonctionnalité que vous aimeriez voir ajoutée ? Ouvrez un ticket sur le [suivi des tickets](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues).

## Informations à inclure dans un rapport de bug

Plus vous fournissez de contexte, plus vite nous pourrons reproduire et corriger le problème :

1. **Système d'exploitation et version** (par exemple macOS 15 Apple Silicon, Windows 11, Ubuntu 24.04).
2. **Format et taille approximative du jeu de données** (SEG-Y / Zarr / MDIO, par ex. `12 Go SEG-Y, 3D`).
3. **Emplacement des données** (SSD local, Lustre/NFS, SSH/SFTP, S3, Yandex Cloud, GCS ou HTTPS).
4. **Détails d'en-tête (pour les problèmes SEG-Y) :** Une capture d'écran de la vue **En-têtes / Structure** (montrant l'en-tête binaire, **Géométrie et ordre des octets** et les premières lignes des en-têtes de traces) — sans partager d'amplitudes sismiques propriétaires.
5. **Étapes exactes pour reproduire** et le message affiché dans la barre d'état inférieure.

## Problèmes de sécurité

Si vous découvrez une vulnérabilité de sécurité (par exemple liée à la gestion des identifiants ou à l'analyse des commandes SSH), veuillez suivre [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md).
