# Votre première étude en 5 minutes

Ce court guide pas à pas vous accompagne depuis l'ouverture d'un dossier de données sismiques jusqu'à la navigation en 2D, la rotation d'un cube 3D et l'inspection du spectre d'une trace.

## 1. Préparer une étude d'exemple

Vous pouvez utiliser n'importe quel dossier sur votre ordinateur contenant un ou plusieurs jeux de données `.sgy` / `.segy`, Zarr ou MDIO.

Si vous n'avez pas d'étude sous la main, l'étude sismique 3D ouverte **Netherlands Offshore F3 Block** (fournie par dGB Earth Sciences / NLOG sous licence CC BY-SA) est idéale pour tester :

- Téléchargez le volume SEG-Y 3D F3 depuis [TerraNubis (F3 Demo)](https://terranubis.com/datainfo/F3-Demo-2023) et placez-le dans un dossier tel que `~/Seismic/F3_Netherlands/`.

## 2. Ouvrir le dossier du projet

Simple Seismic Viewer fonctionne par **dossiers de projet** plutôt que par fichiers isolés — chaque jeu de données contenu dans le dossier apparaît dans la barre latérale **Objets du projet**, et vos dispositions d'espaces de travail sont enregistrées automatiquement pour chaque dossier.

=== "macOS"
    Appuyez sur ++cmd+o++ ou choisissez **Fichier → Ouvrir un dossier local...** (ou glissez le dossier depuis le Finder dans la fenêtre).

=== "Windows"
    Appuyez sur ++ctrl+o++ ou choisissez **Fichier → Ouvrir un dossier local...** (ou glissez le dossier depuis l'Explorateur de fichiers dans la fenêtre).

=== "Linux"
    Appuyez sur ++ctrl+o++ ou choisissez **Fichier → Ouvrir un dossier local...** (ou glissez le dossier depuis votre gestionnaire de fichiers dans la fenêtre).

![Exploration sismique 2D](../assets/2d-exploration.png)

## 3. Afficher une section 2D et parcourir les coupes

1. Glissez votre étude 3D depuis **Objets du projet** à gauche vers la fenêtre de visualisation principale.
2. Utilisez la barre d'outils en haut de la fenêtre :
   - Basculez entre **Inline**, **Crossline**, **Coupe Z** (coupe temps) et **Coupe arbitraire**.
   - Cliquez sur `<` / `>` pour avancer ou reculer dans les coupes, ou modifiez le pas à côté des flèches.
   - Activez **1:1** pour verrouiller les proportions réelles, ou cliquez sur l'icône de palette pour afficher la **Barre de couleurs**.
3. Déplacez-vous par cliquer-glisser sur la section et zoomez à la molette ou par pincement sur le pavé tactile.

!!! tip "Votre cube semble mélangé ou s'ouvre comme une ligne 2D ?"
    Certains exports SEG-Y stockent les numéros d'inline et de crossline dans des octets d'en-tête non standard. Si Simple Seismic Viewer détecte une grille 3D à un autre emplacement d'octets, une bannière bleue apparaît en haut de l'espace de travail — cliquez sur **Utiliser ceux-ci** pour corriger en un clic. Voir [Ouvrir un SEG-Y et corriger sa géométrie](../workflows/segy-geometry.md).

## 4. Passer au cube 3D interactif

1. Cliquez sur le bouton **`2D` / `3D`** dans le coin supérieur droit de la barre de la fenêtre.
2. Faites glisser pour faire pivoter le cube 3D et utilisez la molette ou le pincement pour zoomer.
3. Ouvrez **Objets de la fenêtre** (l'icône de liste en haut à gauche de la fenêtre) pour activer/désactiver les plans **Inline**, **Crossline** et **Z**, activer le mode **Découpe 3D** ou trancher selon un **Plan de coupe** arbitraire.

![Vue cube 3D](../assets/3d-cube.png)

## 5. Inspecter une trace individuelle et son spectre

1. Repassez en **2D** et cliquez n'importe où sur la section sismique.
2. Un panneau **Trace 1D** s'ouvre et affiche la forme d'onde exacte à cet endroit ainsi que son spectre **FFT Amplitude et phase**.
3. Essayez d'activer l'**AGC** ou d'ajuster les fréquences de coupure du **Passe-bande (`f1`–`f4`)** pour tester un filtre à la volée.
4. Appuyez sur ++esc++ lorsque vous souhaitez fermer l'inspecteur de trace 1D.

## Pour aller plus loin

- Faites une [Visite de l'interface](interface-tour.md) de 2 minutes pour repérer chaque commande.
- Connectez-vous à votre cluster dans [Visualiser des données sur un cluster HPC](../workflows/hpc-cluster.md).
- Comparez deux passes de traitement côte à côte dans [Comparer deux passes de traitement](../workflows/compare-runs.md).
