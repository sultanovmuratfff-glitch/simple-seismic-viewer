# Suivre les itérations FWI / RTM en direct (4D)

Lors d'une **Inversion de forme d'onde complète (FWI)**, d'itérations **RTM** ou d'un suivi de réservoir **4D time-lapse**, vous disposez souvent de dizaines de cubes 3D (`vp_iter_000.sgy`, `vp_iter_001.sgy`, ...) dans un dossier local ou sur le cluster. Simple Seismic Viewer les transforme en une animation 4D fluide — et peut surveiller le dossier en direct pendant que votre cluster écrit de nouvelles itérations.

![Animation sismique 4D de 60 itérations en vue Découpe 3D](../assets/4d-animation.gif)

## 1. Construire une série d'animation 4D

1. Ouvrez le dossier local ou distant contenant vos cubes d'itérations (par exemple via [SSH sur votre cluster HPC](hpc-cluster.md)).
2. Choisissez **Outils → Animation 4D...** pour ouvrir le créateur d'**Animation 4D**.
3. Donnez un nom à la série (comme `FWI Velocity Updates`), filtrez/sélectionnez vos cubes d'itérations dans l'ordre et cliquez sur **Enregistrer**.
4. La série apparaît sous **Animations 4D** dans **Objets du projet**. Glissez-la sur n'importe quelle fenêtre 2D ou 3D.

!!! tip "Un nommage cohérent fait gagner du temps"
    Des noms complétés par des zéros tels que `vp_iter_000.sgy`, `vp_iter_001.sgy`, ..., `vp_iter_059.sgy` se trient automatiquement dans l'ordre numérique exact.

## 2. Parcourir, lire et verrouiller l'échelle de couleurs

Une fois une série 4D chargée dans une fenêtre, le **curseur 4D** apparaît au bas du panneau :

- Cliquez sur **Lecture / Pause** ou faites glisser le curseur d'image pour parcourir les itérations en 2D ou en 3D (y compris en mode **Découpe 3D**).
- Réglez les **IPS** et activez **Boucle** selon vos besoins.
- Activez **Écrêtage verrouillé** afin que l'échelle de couleurs reste fixe sur toutes les images — vous observez ainsi la véritable évolution des vitesses ou des amplitudes au lieu d'un rééchelonnement automatique par image.
- Placez deux fenêtres côte à côte (`Grille : 1 × 2`), activez **Lier**, et regardez une Inline 2D et une Découpe 3D s'animer de manière synchronisée.

## 3. Suivre un calcul de cluster en cours en mode En direct

1. Activez **En direct** sur le curseur 4D.
2. Toutes les quelques secondes, Simple Seismic Viewer vérifie le dossier (local ou distant SSH/Cloud) pour détecter les fichiers nouvellement écrits ou mis à jour correspondant à votre série et ajoute automatiquement les nouvelles itérations dès leur arrivée.
3. Comme seule la coupe visible de chaque image est lue, vous pouvez suivre un calcul FWI de plusieurs téraoctets depuis votre ordinateur portable sans ralentir le cluster.

## En cas de problème

- **La luminosité saute d'une itération à l'autre :** Activez **Écrêtage verrouillé** sur le curseur 4D, ou définissez une plage **Manuel** `[Min, Max]` dans **Objets de la fenêtre**.
- **Les nouvelles itérations n'apparaissent pas en mode En direct :** Assurez-vous que le calcul sur le cluster a terminé d'écrire et de fermer le fichier (les fichiers partiels encore en écriture peuvent avoir des en-têtes incomplets jusqu'au vidage tampon). Cliquez sur l'icône d'actualisation dans **Objets du projet** pour forcer une réanalyse immédiate.
