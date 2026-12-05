# Paramètres : cache, stockage et réseau

Ouvrez **Cache et stockage** depuis l'icône d'engrenage en bas de la barre d'icônes à gauche, via **Outils → Cache et stockage...**, ou en cliquant sur l'indicateur de cache dans le coin inférieur droit de la barre d'état.

## Cache mémoire et disque

Les coupes récemment visualisées sont conservées en mémoire et sur disque afin que le retour en arrière ou la réouverture d'une étude soit instantané et évite des transferts réseau redondants.

| Paramètre | Défaut | Plage | Effet |
| :--- | :---: | :---: | :--- |
| **Budget RAM** | `1 Go` | `64 Mo – 8 Go` | Mémoire réservée aux coupes 2D récemment consultées. Augmentez cette valeur si vous parcourez de grandes séries 4D ou de nombreuses fenêtres liées. |
| **Budget disque** | `10 Go` | `jusqu'à 100 Go` | Espace disque local utilisé pour les index de géométrie d'études irrégulières (`.idx`) et les blocs distants mis en cache. |
| **Vider la RAM / le disque** | — | — | Libère immédiatement les coupes et index en cache sans toucher à vos fichiers sismiques. |

## Mode d'accès au stockage local

Sous **Moteur d'E/S local**, vous pouvez choisir la manière dont les fichiers locaux sont lus :

- **`Auto (mmap)`** *(recommandé)* — Choisit automatiquement un accès mémoire direct rapide sur les SSD locaux et des lectures par blocs adaptées au réseau sur les disques de cluster partagés (Lustre / NFS).
- **`Mmap`** — Optimal pour les disques locaux NVMe / SSD rapides.
- **`Pread`** — Passez à ce mode si la navigation paraît lente sur un système de fichiers réseau partagé (Lustre, GPFS ou NFS).

## Gestion des index de géométrie (`.idx`)

Pour les grandes études SEG-Y irrégulières (plus de 50 000 traces avec des bins manquants ou une géométrie non rectangulaire), la fenêtre **Cache et stockage** liste chaque volume chargé avec son état de géométrie :

- Cliquez sur **Construire .idx** pour analyser une seule fois les en-têtes de traces et enregistrer un index de géométrie compact dans votre cache disque local.
- Vous pouvez suivre la progression et annuler l'indexation à tout moment sans figer l'interface.
- Une fois construit, la réouverture de la même étude (même via SSH ou S3) utilise immédiatement l'index en cache.

## Emplacement des fichiers de paramètres et de cache

=== "macOS"

    - **Espaces de travail et paramètres d'en-tête SEG-Y :** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **Profils distants enregistrés (métadonnées non secrètes) :** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **Secrets (clés S3/GCS) :** **Trousseau macOS** (Keychain)
    - **Cache disque et index `.idx` :** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **Espaces de travail et paramètres d'en-tête SEG-Y :** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **Profils distants enregistrés (métadonnées non secrètes) :** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **Secrets (clés S3/GCS) :** **Gestionnaire d'informations d'identification Windows**
    - **Cache disque et index `.idx` :** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **Espaces de travail et paramètres d'en-tête SEG-Y :** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **Profils distants enregistrés (métadonnées non secrètes) :** `~/.config/SimpleSeismicViewer/profiles.json`
    - **Secrets (clés S3/GCS) :** **Linux Secret Service** (GNOME Keyring / KWallet)
    - **Cache disque et index `.idx` :** `~/.cache/SimpleSeismicViewer/`
