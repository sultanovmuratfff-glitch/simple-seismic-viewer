# Ouvrir un SEG-Y et corriger sa géométrie

Les fichiers SEG-Y issus de différents logiciels de traitement ou d'exports d'archives ne placent pas toujours les numéros d'**Inline** et de **Crossline** aux positions d'octets standard Rev 1 (`189` et `193`), et certains outils écrivent en **Little-endian** plutôt qu'au format standard **Big-endian**.

Simple Seismic Viewer gère les deux automatiquement — et vous offre des contrôles avec aperçu en direct lorsqu'un fichier nécessite un ajustement manuel.

![Inspecteur d'en-têtes et de structure](../assets/headers-structure.png)

## 1. Détection automatique (la majorité des fichiers)

Lorsque vous ouvrez un dossier contenant des fichiers SEG-Y :

1. **L'ordre des octets est détecté automatiquement** (Big-endian ou Little-endian), y compris via les marqueurs SEG-Y Rev 2 et les vérifications de l'en-tête binaire. Les fichiers Little-endian affichent un badge `LE` dans **Objets du projet**.
2. **Les octets standard (`189 / 193`) sont vérifiés en premier.** S'ils forment une grille 3D régulière, le volume s'ouvre immédiatement sans aucune invite.
3. **Si les octets standard ne forment pas de grille 3D**, la visionneuse analyse un échantillon d'en-têtes de traces pour voir si une autre paire d'octets d'en-tête forme une grille 3D propre.
   - Lorsqu'une correspondance fiable est trouvée, une bannière bleue apparaît en haut de votre espace de travail :
     > *`survey.sgy: Inline/crossline not found in standard bytes (189/193). Found a 3D grid using bytes 9 / 21 (est. 651 × 951).`*
   - Cliquez sur **Utiliser ceux-ci** pour rouvrir immédiatement le cube en volume 3D, **Détails...** pour inspecter d'abord les valeurs, ou **Conserver tel quel** si le fichier est véritablement une ligne 2D.

## 2. Définir manuellement des octets d'en-tête personnalisés (avec aperçu en direct)

Si vous connaissez les positions d'octets exactes d'après le rapport de traitement ou l'en-tête EBCDIC (ou si vous souhaitez les vérifier) :

1. Cliquez sur le jeu de données dans **Objets du projet**, puis cliquez sur l'icône **En-têtes / Structure** (icône tableau) dans la barre d'icônes à gauche.
2. Dépliez **Géométrie et ordre des octets** sous l'en-tête textuel EBCDIC.
3. Choisissez l'**Ordre des octets** (`Auto`, `Big-endian` ou `Little-endian`) si nécessaire.
4. Saisissez les positions base 1 pour **Octet inline** et **Octet crossline** — ou cliquez sur **Détecter automatiquement** pour relancer la recherche, ou **Standard (189 / 193)** pour rétablir les octets standard.
5. Dépliez **Avancé (CDP X/Y, scalaire, taille d'entier)** si votre fichier utilise `int16` au lieu de `int32`, ou stocke **CDP X / CDP Y** ou le **Scalaire coord.** à des emplacements non standard.
6. Vérifiez l'**aperçu en direct** juste en dessous des champs :
   - Vert : **Grille 3D régulière** avec le nombre exact d'inlines × crosslines.
   - Ambre : **Grille 3D irrégulière** — la visionneuse construira un petit index de géométrie une seule fois et le mettra en cache sur disque.
   - Rouge : **Les valeurs semblent constantes ou incohérentes** — ajustez les numéros d'octets avant d'appliquer.
7. Cochez éventuellement **Appliquer à tous les fichiers SEG-Y de ce dossier** si tous les fichiers de la livraison partagent la même disposition d'en-tête.
8. Cliquez sur **Appliquer et rouvrir**.

## 3. Mémorisation des paramètres

Les paramètres sont enregistrés automatiquement par dossier selon la priorité **fichier → dossier → automatique** :

- Un paramètre appliqué à un seul fichier n'est mémorisé que pour ce fichier.
- Cocher **Appliquer à tous les fichiers SEG-Y de ce dossier** s'applique à tous les fichiers SEG-Y de ce dossier qui n'ont pas leur propre surcharge par fichier.
- Il n'existe aucune surcharge globale entre dossiers sans rapport, de sorte que les études SEG-Y standard d'autres projets ne sont jamais affectées.
- Cliquez sur **Réinitialiser en auto / standard** à tout moment pour effacer les paramètres personnalisés d'un fichier.

## 4. Études irrégulières et indexation

Si votre étude 3D comporte des traces manquantes, des coins vides ou une géométrie d'acquisition non rectangulaire :

- Les études petites et moyennes (jusqu'à 50 000 traces) sont indexées automatiquement à l'ouverture.
- Les grandes études irrégulières s'ouvrent immédiatement en mode **repli 2D** afin de ne jamais vous faire attendre sur un réseau ou un lien de cluster lent. Pour construire l'index 3D exact à la demande, ouvrez **Outils → Cache et stockage...** et cliquez sur **Construire .idx** à côté du volume. L'index est conservé dans votre cache disque local pour que l'étude s'ouvre instantanément la fois suivante.

## En cas de problème

- **La section semble mélangée ou en diagonale :** Inline et Crossline sont peut-être inversés, ou l'un d'eux est un champ sur 2 octets (`int16`) au lieu de 4 octets (`int32`). Ouvrez **Géométrie et ordre des octets → Avancé** et inspectez les 6 premières lignes dans le tableau d'aperçu en direct.
- **Les amplitudes ressemblent à du bruit aléatoire ou à d'énormes pics (`1e+38`) :** Le fichier est probablement en **Little-endian** (ou le code de format d'échantillon de l'en-tête binaire est erroné). Essayez de basculer **Ordre des octets** entre **Big-endian** et **Little-endian** dans **Géométrie et ordre des octets**.
- **Mon étude contient plusieurs déports par bin Inline/Crossline (pré-sommation / 5D) :** Ouvrez **Filtres d'en-tête** dans **Objets de la fenêtre** (ou dans **En-têtes / Structure**) pour filtrer par `Offset` (déport), `CDP` ou tout octet personnalisé, ou passez la gestion des doublons sur **Sommation moyenne**.
