# Glossaire

Définitions simples des termes sismiques et de la visionneuse utilisés dans ce guide.

**AGC (Contrôle automatique de gain)**
:   Normalisation d'amplitude sur fenêtre glissante qui amplifie les réflexions profondes faibles afin qu'elles restent visibles à côté des arrivées superficielles fortes.

**CDP (Point milieu commun / Common Depth Point) / CMP**
:   Bin de point milieu sur la grille du sous-sol ; `CDP X` et `CDP Y` stockent ses coordonnées cartographiques (mises à l'échelle par le scalaire de coordonnées à l'octet 71).

**Coupe arbitraire (Arbitrary Cut)**
:   Coupe oblique verticale ou inclinée à travers un cube 3D selon n'importe quel azimut et pendage, sans restriction aux axes inline ou crossline.

**Coupe temps (Coupe Z / Time Slice)**
:   Coupe horizontale en vue en plan à travers un cube sismique 3D à temps double (ms) ou profondeur constant(e).

**Crossline (Xline)**
:   Section verticale 2D perpendiculaire à la direction principale d'acquisition (inline).

**Écrêtage par centile asymétrique / symétrique (`Asym. %` / `Sym. %`)**
:   Sélection automatique de la plage de la palette de couleurs. Utilisez **Sym. %** (centré autour de zéro) pour les amplitudes de réflexion sismique, et **Asym. %** pour les grandeurs strictement positives telles que la vitesse ($V_p$) ou l'impédance.

**En-tête textuel EBCDIC**
:   Bloc de texte lisible de 3 200 octets au début d'un fichier SEG-Y, contenant généralement l'historique d'acquisition et de traitement, la projection et les emplacements d'octets d'en-tête.

**Filtre passe-bande Ormsby**
:   Filtre fréquentiel trapézoïdal à phase nulle défini par quatre fréquences de coupure (`f1`–`f2`–`f3`–`f4` Hz) pour isoler une bande de fréquences lors du CQ de trace.

**FWI (Inversion de forme d'onde complète)**
:   Méthode itérative d'imagerie sismique qui met à jour un modèle de vitesse du sous-sol sur des dizaines d'itérations — souvent inspectée sous forme d'**Animation 4D**.

**Index de géométrie (`.idx`)**
:   Petite table de correspondance mise en cache et créée une seule fois pour les études SEG-Y 3D irrégulières (avec traces manquantes ou contours non rectangulaires) afin que les ouvertures et coupes ultérieures soient instantanées.

**Inline**
:   Section verticale 2D parallèle à la direction principale d'acquisition.

**MDIO / Zarr**
:   Formats modernes de stockage sismique par blocs, conçus pour le cloud, permettant un tranchage rapide sur les trois axes (Inline, Crossline et Coupe temps) via S3, GCS, HTTP ou SSH.

**Ordre des octets (Big-endian / Little-endian)**
:   Ordre dans lequel les nombres multi-octets sont stockés dans un fichier SEG-Y. Les fichiers SEG-Y traditionnels sont en **Big-endian**, tandis que Seismic Unix et certains exports PC écrivent en **Little-endian**. Simple Seismic Viewer le détecte automatiquement.

**Rideau glissant (Swipe Curtain)**
:   Mode de fusion des couches doté d'un séparateur déplaçable qui révèle le jeu de données A d'un côté et le jeu de données B de l'autre.

**Volume dérivé**
:   Volume virtuel calculé à la volée à partir de deux volumes chargés (comme `Brut A - B`, `Abs |A - B|` ou `RMS` par trace) sans écrire de nouveau fichier sur le disque.
