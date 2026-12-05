# Visite de l'interface

Simple Seismic Viewer est organisé autour de cinq zones claires afin de garder plusieurs vues, les en-têtes et les connexions distantes à portée de main sans encombrement.

![Espace de travail Simple Seismic Viewer](../assets/2d-exploration.png)

## 1. Barre d'icônes à gauche

La bande étroite tout à gauche permet de changer de contexte en un clic :

- **Espaces de travail `1`–`15`** : Quinze espaces de travail indépendants, repérés par couleur et mémorisés automatiquement pour chaque dossier de projet. Utilisez l'espace 1 pour le tranchage 3D général, l'espace 2 pour les comparaisons CQ, l'espace 3 pour les animations 4D, etc.
- **En-têtes / Structure** *(icône tableau)* : Bascule la zone principale pour inspecter les en-têtes textuels/binaires/traces SEG-Y, corriger les octets de géométrie ou explorer la hiérarchie et les attributs Zarr/MDIO.
- **Afficher/masquer les objets du projet** *(icône barre latérale)* : Affiche ou masque la barre latérale Objets du projet (++cmd+backslash++ sur macOS, ++ctrl+backslash++ sur Windows/Linux, ou ++shift+f11++).
- **Paramètres** *(icône engrenage en bas)* : Ouvre les paramètres **Cache, stockage et E/S réseau**.

## 2. Barre latérale Objets du projet

Liste tous les jeux de données détectés dans le dossier local ou distant actuel, regroupés en **Animations 4D**, **SEG-Y**, **Zarr / MDIO** et volumes **Dérivés** :

- **Cliquez** sur un jeu de données pour le sélectionner dans la vue **En-têtes / Structure**.
- **Glissez** n'importe quel jeu de données ou animation 4D sur une fenêtre de visualisation pour l'afficher ou le superposer.
- De petits badges à côté d'un nom SEG-Y indiquent des réglages de lecture particuliers (par exemple `LE` pour Little-endian ou `9/21` pour des octets inline/crossline personnalisés).
- Les liens symboliques dans les dossiers locaux sont suivis automatiquement et signalés par une icône de lien.

## 3. Barre d'espace de travail et grille (`Grille : N × M`)

En haut de l'espace de travail :

- Définissez n'importe quelle grille **`N × M`** de fenêtres (par exemple `1 × 2` pour une comparaison côte à côte ou `2 × 2` pour Inline / Crossline / Coupe Z / 3D).
- Faites glisser le séparateur entre les panneaux pour les redimensionner, ou cliquez sur **Ajuster** pour rétablir des proportions égales.
- Activez **Lier** sur les fenêtres souhaitées pour synchroniser les indices de coupe, le zoom, le panoramique, l'orientation de la caméra 3D et la lecture des images 4D.

## 4. Barre d'outils de fenêtre et Objets de la fenêtre

Chaque fenêtre de visualisation dispose de sa propre barre d'en-tête compacte :

- **Objets de la fenêtre** *(icône liste)* : Ouvre le tiroir de commandes propre à la fenêtre pour régler **Gain**, **Écrêtage** (`Sym. %`, `Asym. %`, `Manuel`), **Palette**, **Couleur / Wiggle / Polarité**, **Fusion des couches**, **Filtres d'en-tête** et la visibilité des plans du **Cube 3D**.
- **Axe de coupe et sélecteur** : Choisissez **Inline**, **Crossline**, **Coupe Z** ou **Coupe arbitraire**, avancez avec `<` / `>` et réglez le pas d'incrément.
- **Étirement et `1:1`** : Ajustez indépendamment l'étirement horizontal (`L :`) et vertical (`H :`), cliquez sur **Réinitialiser**, ou verrouillez les proportions réelles **`1:1`**.
- **Superpositions** : Activez **Barre de couleurs**, **Lignes Z** (lignes de grille), **Graphe d'en-tête** (déport, CDP X, altitude, etc.) et le mode **`2D` / `3D`**.

## 5. Barre d'état inférieure

- **Gauche — Pastille Distant** : Indique si vous parcourez un dossier local ou un emplacement distant SSH/Cloud. Cliquez dessus à tout moment pour ouvrir les **Connexions distantes** (++cmd+shift+o++ / ++ctrl+shift+o++).
- **Milieu — Message d'état** : Signale la dernière action ou un éventuel avertissement (survolez pour lire les chemins ou messages longs).
- **Droite — Indicateur Cache et réseau** : Débit réseau en direct, transferts actifs et utilisation du cache mémoire/disque. Cliquez dessus pour ouvrir les paramètres **Cache et stockage**.
