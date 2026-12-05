# CQ rapide de trace : spectre, AGC, passe-bande et en-têtes

Simple Seismic Viewer intègre des outils de contrôle qualité rapides et non destructifs pour vérifier le contenu fréquentiel, tester des filtres, mesurer des temps de trajet et des distances, et inspecter les en-têtes de trace sans quitter la visionneuse.

## 1. Inspecter une trace 1D et son spectre de fréquences

1. Dans n'importe quelle fenêtre **2D**, **cliquez sur une trace**.
2. Un panneau **Trace 1D** s'ouvre à côté de la section et affiche :
   - La forme d'onde 1D brute (amplitude en fonction du temps).
   - Le **Spectre d'amplitude FFT** et le **Spectre de phase** (en Hz).
3. Appuyez sur ++esc++ (ou cliquez sur le bouton de fermeture) pour désélectionner la trace.

## 2. Tester l'AGC et le filtre passe-bande Ormsby à la volée

Les filtres s'exécutent en mémoire sur les données affichées — vos fichiers d'origine ne sont jamais modifiés :

- **AGC sur section 2D :** Ouvrez **Objets de la fenêtre** et activez **AGC** (avec longueur de fenêtre réglable en ms) pour équilibrer les réflecteurs profonds faibles par rapport aux arrivées superficielles fortes.
- **Traitement du signal sur trace 1D :** Dans la fenêtre **Trace 1D**, activez **AGC RMS**, appliquez un **filtre passe-bande Ormsby (`f1`–`f2`–`f3`–`f4` Hz)** à phase nulle, ou testez le **rééchantillonnage**, et observez immédiatement la réponse de la forme d'onde et du spectre FFT.

## 3. Mesurer distances et temps de trajet avec la Règle

1. Appuyez sur ++r++ (ou cliquez sur **Règle** dans **Objets de la fenêtre**) sur une fenêtre 2D active.
2. Cliquez sur deux points de la section sismique pour mesurer :
   - La distance horizontale en traces / coordonnées ($\Delta x$, en mètres ou en pieds à l'aide des coordonnées `CDP X / CDP Y` mises à l'échelle lorsqu'elles sont présentes).
   - L'écart vertical de temps / profondeur ($\Delta t$ en ms).
   - La pente / vitesse apparente.
3. Appuyez de nouveau sur ++r++ pour quitter le mode règle.

## 4. Tracer des courbes d'en-tête de trace au-dessus de la section

1. Cliquez sur l'icône **Graphe d'en-tête** dans la barre d'outils de la fenêtre.
2. Dans **Objets de la fenêtre**, choisissez l'en-tête de trace à tracer en haut de la section 2D :
   - `Déport`, `CDP X`, `CDP Y`, `Altitude`, `Inline / Crossline`, ou `N° de trace`.

Cela permet de repérer immédiatement les déports manquants, les sauts de coordonnées ou les anomalies statiques juste au-dessus de l'image sismique.

## 5. Parcourir les en-têtes EBCDIC, binaires et de traces

Cliquez sur l'icône **En-têtes / Structure** (icône tableau) dans la barre d'icônes à gauche pour ouvrir l'inspecteur complet :

![Inspecteur d'en-têtes et de structure](../assets/headers-structure.png)

- **Colonne de gauche :** En-tête textuel EBCDIC, paramètres **Géométrie et ordre des octets**, résumé de l'en-tête binaire et **Filtres d'en-tête** (pour le filtrage multi-en-têtes 5D/pré-sommation et la `Sommation moyenne`).
- **Colonne centrale :** Tableau paginé des **En-têtes de traces** sur des centaines de milliers de traces. Saisissez un numéro de trace dans `#` pour accéder directement à n'importe quelle trace.
- **Colonne de droite :** Cliquez sur n'importe quelle ligne du tableau d'en-têtes de traces pour charger et inspecter à la demande les valeurs exactes des échantillons de cette trace.
- Faites glisser les séparateurs verticaux entre les colonnes pour les redimensionner.

## En cas de problème

- **La règle affiche un nombre de traces au lieu de mètres :** Les en-têtes `CDP X / CDP Y` du fichier sont peut-être nuls ou situés dans des octets non standard. Vérifiez **En-têtes / Structure → Géométrie et ordre des octets → Avancé** pour contrôler où sont stockés `CDP X`, `CDP Y` et `Scalaire coord.`.
- **L'axe des fréquences de la FFT semble erroné :** Vérifiez le **Pas d'échantillonnage (µs)** dans l'en-tête binaire sous **En-têtes / Structure**.
