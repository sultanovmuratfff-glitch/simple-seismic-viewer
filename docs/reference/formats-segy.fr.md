# Formats pris en charge et octets d'en-tête SEG-Y

Simple Seismic Viewer ouvre des études volumineuses sans charger des volumes entiers en RAM — seules les coupes que vous visualisez sont lues depuis le disque ou le réseau.

## Formats sismiques pris en charge

| Format | Extensions / Structure | Ce qui est pris en charge |
| :--- | :--- | :--- |
| **SEG-Y** | `.sgy`, `.segy` | Rev 0, Rev 1 et Rev 2 ; **Big-endian et Little-endian** (auto-détecté ou manuel) ; lignes 2D, cubes 3D réguliers, études 3D irrégulières, filtrage multi-en-têtes pré-sommation/5D et `Sommation moyenne`, et en-têtes textuels étendus. |
| **Zarr** | Dossier `.zarr/` ou préfixe distant | Tableaux N-D par blocs Zarr **v2** et **v3** avec compression **Blosc**, **Zstd**, **Gzip** et **ZFP** sur disque local, SSH/SFTP, S3, GCS et HTTPS. |
| **MDIO** | Dossier `.mdio/` ou préfixe distant | Dépôts sismiques natifs **MDIO v0** et **v1** sur disque local, SSH/SFTP, S3, GCS et HTTPS. |
| **Volumes dérivés** | Virtuel (en mémoire) | `Brut (A - B)`, `Abs |A - B|`, `L1 par trace`, `L2 par trace` et `RMS par trace` calculés à la volée par coupe — rien n'est écrit sur le disque. |

## Formats d'échantillons SEG-Y

Les deux ordres d'octets **Big-endian** et **Little-endian** sont pris en charge pour tous les formats d'échantillons ci-dessous :

| Code d'en-tête binaire (octets 3225–3226) | Format | Octets / échantillon |
| :---: | :--- | :---: |
| `1` | Virgule flottante IBM 32 bits | 4 |
| `2` | Entier signé 32 bits | 4 |
| `3` | Entier signé 16 bits | 2 |
| `5` | Virgule flottante IEEE 32 bits | 4 |
| `6` | Virgule flottante IEEE 64 bits (Rev 2) | 8 |
| `8` | Entier signé 8 bits | 1 |
| `9` | Entier signé 64 bits (Rev 2) | 8 |
| `10` | Entier non signé 32 bits (Rev 2) | 4 |
| `11` | Entier non signé 16 bits (Rev 2) | 2 |
| `12` | Entier non signé 64 bits (Rev 2) | 8 |
| `16` | Entier non signé 8 bits (Rev 2) | 1 |

!!! note "Codes anciens non pris en charge"
    Le code `4` (virgule fixe avec gain) et les codes entiers 24 bits (`7`, `15`) ne sont pas pris en charge ; la visionneuse affiche un message d'erreur clair si un fichier les utilise.

## Positions par défaut des octets d'en-tête de trace SEG-Y

Par défaut, Simple Seismic Viewer lit les positions d'en-tête de trace standard SEG-Y Rev 1 / Rev 2 (numéros d'octets base 1 dans l'en-tête de trace de 240 octets) :

| Champ | Octets par défaut (base 1) | Type | Utilisation | Configurable ? |
| :--- | :---: | :---: | :--- | :---: |
| **Numéro d'inline** | `189–192` | `int32` | Géométrie de grille 3D, étiquettes d'axes | Oui (auto-détection ou manuel `int32`/`int16`) |
| **Numéro de crossline** | `193–196` | `int32` | Géométrie de grille 3D, étiquettes d'axes | Oui (auto-détection ou manuel `int32`/`int16`) |
| **CDP X** | `181–184` | `int32` | Distances de la règle, Graphe d'en-tête | Oui (dans *Avancé*) |
| **CDP Y** | `185–188` | `int32` | Distances de la règle, Graphe d'en-tête | Oui (dans *Avancé*) |
| **Scalaire de coordonnées** | `71–72` | `int16` | Mise à l'échelle de `CDP X / Y` (`>0` multiplier, `<0` diviser) | Oui (dans *Avancé*) |
| **CDP** | `21–24` | `int32` | Collections 2D, Filtres d'en-tête | Fixe (ou octet de filtre personnalisé) |
| **Déport (Offset)** | `37–40` | `int32` | Graphe d'en-tête, Filtres d'en-tête | Fixe (ou octet de filtre personnalisé) |
| **Temps initial (`t0`)** | `109–110` | `int16` | Début de l'axe temps vertical (ms) | Fixe |
| **Échantillons par trace** | `115–116` | `int16` | Vérification de l'ordre des octets | Fixe |
| **Pas d'échantillonnage (`dt`)** | `117–118` | `int16` | Pas de l'axe temps vertical (µs) | Fixe |

Pour modifier les octets Inline, Crossline, CDP X/Y ou Scalaire de coordonnées — ou laisser la visionneuse les détecter automatiquement — consultez [Ouvrir un SEG-Y et corriger sa géométrie](../workflows/segy-geometry.md).

## En-têtes textuels étendus

Les fichiers SEG-Y Rev 1 / Rev 2 qui déclarent `N > 0` enregistrements d'en-tête textuel étendu dans les octets `3505–3506` de l'en-tête binaire sont décalés automatiquement de `N × 3200` octets afin que la lecture commence exactement à la première trace.
