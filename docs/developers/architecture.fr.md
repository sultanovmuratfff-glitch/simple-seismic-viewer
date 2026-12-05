# Architecture : comment les données massives restent fluides

Simple Seismic Viewer est écrit en Rust (`edition = 2021`) avec `eframe` / `egui` pour le rendu en mode immédiat et `tokio` pour les E/S non bloquantes en arrière-plan. Chaque jeu de données — qu'il s'agisse d'un cube local de 50 Mo ou d'une étude de 200 Go sur Lustre ou S3 — passe par le même pipeline hors-mémoire.

## Flux de données

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + byte mapping + O(1) probe / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Ordonnancement asynchrone et cache à deux niveaux"]
        Q["SliceScheduler\n(CancelToken par emplacement)"]
        R["Cache LRU RAM\n(Slice2D décodé)"]
        D["Cache LRU Disque\n(index .idx + blocs distants)"]
    end

    subgraph UI["Interface egui en mode immédiat"]
        V2["Vue 2D + Trace 1D / FFT"]
        V3["Cube 3D et Découpe"]
        HD["En-têtes / Structure + Aperçu en direct"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Choix de conception clés

### 1. `ByteStore` unifié et lectures de plages fusionnées
Toutes les E/S SEG-Y passent par le trait `ByteStore` (`src/storage.rs`) :
- **`LocalMmapStore`** : Accès mappé en mémoire zéro-copie pour les SSD locaux.
- **`LocalPreadStore`** : `pread` positionnel avec fusion automatique des plages (`read_ranges_coalesced`, fusionnant les intervalles proches jusqu'à 64 Ko en lectures ≤ 4 Mo) pour Lustre/NFS où les tempêtes de défauts de page `mmap` dégradent le débit.
- **`ObjectStoreByteStore`** (`src/cloud.rs`) : Basé sur Apache `object_store` avec prise en charge S3/Yandex/MinIO, GCS et HTTP(S) ainsi que `NetworkTelemetry` en direct.
- **`SftpByteStore`** (`src/sftp.rs`) : Invoque le binaire système `ssh -s sftp` de l'utilisateur via `openssh-sftp-client`, héritant de `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos et 2FA sans réimplémenter SSH.

### 2. Moteur SEG-Y hors-mémoire (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Détection de l'ordre des octets et rev2 :** Vérifie la constante SEG-Y rev2 (`0x01020304`/`0x04030201` à l'offset binaire 96..100), puis évalue les champs de l'en-tête binaire, la divisibilité de la taille du fichier (avec les en-têtes textuels étendus aux octets 3505–3506) et la cohérence de la première trace.
- **Sondage de grille régulière en O(1) :** Recherche dichotomique de la première transition inline/crossline et vérification d'environ 28 points de sondage répartis dans le cube avant de déclarer `RegularInlineMajor` ou `RegularXlineMajor`.
- **Découverte automatique des octets d'en-tête :** Lorsque les octets standard `189 / 193` ne forment pas de grille 3D, `detect_geometry_bytes` analyse un mélange compact d'en-têtes de traces consécutives et espacées pour évaluer les paires candidates `(inline, crossline)` tout en dédupliquant les alias de sous-tranches `int32`/`int16` et en pénalisant les coordonnées UTM.
- **Cache `.idx` compact (`VPIDX001`) :** Les études irrégulières mettent en cache sur disque leur table de correspondance `(inline, crossline) -> trace_idx`, indexée par `(uri, file_len, mtime, endian + mapping tag)` afin que les mappages d'octets personnalisés n'entrent jamais en collision avec les index standard.

### 3. Zarr et MDIO natifs pour le cloud (`src/zarr_ooc.rs`)
- Construit sur `zarrs` + `zarrs_object_store` avec les codecs Blosc, Zstd, Gzip et ZFP.
- L'ouverture prioritaire par métadonnées `statsV1` évite de scanner les blocs à l'ouverture.
- Lecture parallèle sur 48 flux avec aperçu progressif par blocs sur les axes Inline, Crossline et Coupe temps.

### 4. `SliceScheduler` non bloquant et cache LRU à deux niveaux (`src/cache.rs`)
- Chaque emplacement de fenêtre `(win_id, vol_id, plane_tag)` suit un `CancelToken`. Le passage rapide à une nouvelle coupe annule immédiatement les requêtes obsolètes en cours afin que l'interface reste à 60 FPS même sur des liens à forte latence.
- Les tampons `Slice2D` décodés résident dans un cache LRU en RAM à budget d'octets ; les blocs distants et les index `.idx` persistent dans un cache LRU disque borné.

### 5. Sécurité et intégration système
- Les secrets sont stockés via `keyring` (Trousseau macOS, Gestionnaire d'informations d'identification Windows, Linux Secret Service).
- Barre de menus native macOS (`muda`) et `NSWindow.allowsAutomaticWindowTabbing = false` via `objc2-app-kit`.
