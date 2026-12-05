# Comparer deux passes de traitement

Que vous compariez **PSTM et PSDM**, vérifiiez **avant et après débruitage**, ou inspectiez un **modèle de vitesse superposé à une image sismique**, Simple Seismic Viewer propose trois moyens rapides de comparer des jeux de données : panneaux liés côte à côte, fusion de couches dans une même fenêtre, et volumes de Différence / Norme calculés à la volée.

![Espace de travail de comparaison côte à côte liée](../assets/compare-runs.png)

## Option 1 — Vue liée côte à côte

1. Dans la barre supérieure de l'espace de travail, réglez **`Grille : 1 × 2`**.
2. Glissez la passe A (par exemple `pstm_stack.sgy`) dans la Fenêtre `#1`, et la passe B (`psdm_stack.sgy`) dans la Fenêtre `#2`.
3. Cliquez sur le bouton **Lier** dans la barre d'outils en haut à droite des deux fenêtres.
4. Désormais, le changement de coupe, le panoramique, le zoom ou l'orbite 3D déplacent les deux fenêtres de concert.

## Option 2 — Superposer et balayer dans une seule fenêtre

1. Glissez **à la fois** la passe A et la passe B dans la **même** fenêtre de visualisation.
2. Ouvrez **Objets de la fenêtre** (l'icône de liste en haut à gauche de la fenêtre).
3. Réglez chaque couche indépendamment — par exemple, attribuez à un modèle de vitesse une palette séquentielle (**Turbo** ou **Viridis**) avec un écrêtage **Asym. %**, et conservez l'image sismique en **Niveaux de gris** ou **Rouge-Blanc-Bleu** avec un écrêtage **Sym. %**.
4. Choisissez un mode de **Fusion des couches** :

| Mode de fusion | Idéal pour |
| :--- | :--- |
| **Rideau glissant** | Faire glisser un séparateur vertical ou horizontal sur la section pour comparer directement avant/après traitement. |
| **Wiggle / Couleur** | Afficher les traces wiggle sismiques par-dessus un attribut coloré, un modèle de vitesse ou un cube d'impédance. |
| **Alpha** | Fusion par transparence progressive entre deux cubes (idéal pour une vitesse superposée à la réflectivité). |
| **Damier** | Pavés alternés du jeu A et du jeu B pour vérifier l'alignement des réflecteurs sur toute la section. |
| **Entrelacé** | Blocs de traces alternés de A et B pour repérer de subtils décalages de phase ou de temps. |

## Option 3 — Calculer un volume de Différence ou de Norme instantané

Lorsque des écarts subtils sont difficiles à distinguer à l'œil nu, calculez un volume de différence virtuel — **rien n'est écrit sur le disque**, et chaque coupe est calculée à la volée :

1. Choisissez **Outils → Différence / Norme...**.
2. Sélectionnez **Objet A** et **Objet B** (ils doivent partager les mêmes dimensions de grille).
3. Choisissez une métrique :
   - **`Brut (A - B)`** — différence d'amplitude signée (montre le signal résiduel et la polarité).
   - **`Abs |A - B|`** — amplitude absolue de l'écart.
   - **`L1 par trace`** / **`L2 par trace`** / **`RMS par trace`** — normes d'écart par trace pour un contrôle qualité quantitatif rapide.
4. Donnez un nom au volume dérivé et cliquez sur **Calculer et ajouter**. Il apparaît sous **Dérivé** dans **Objets du projet** — glissez-le dans n'importe quelle fenêtre 2D ou 3D comme un jeu de données normal.

!!! tip "Verrouillez l'échelle de couleurs pour des comparaisons équitables"
    Dans **Objets de la fenêtre**, passez l'écrêtage de `Sym. %` à **`Manuel`** et saisissez la même plage `[Min, Max]` dans les deux fenêtres (ou sur le volume de différence) afin que les variations d'amplitude ne soient pas masquées par un rééchelonnement automatique par coupe.

## En cas de problème

- **Erreur de dimensions lors de la création d'un volume de différence :** Les deux jeux de données doivent avoir le même nombre d'inlines, de crosslines et d'échantillons par trace. Vérifiez les dimensions de chaque jeu dans **En-têtes / Structure**.
- **Deux couches semblent décalées en mode Rideau glissant :** Vérifiez que les deux fichiers ont la même numérotation inline/crossline et le même temps initial (`t0`).
