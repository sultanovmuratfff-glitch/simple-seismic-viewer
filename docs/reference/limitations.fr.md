# Limitations connues

Simple Seismic Viewer est conçu pour une visualisation et un contrôle qualité rapides, fiables et en lecture seule. Voici ce qu'il ne fait volontairement **pas** aujourd'hui :

- **Visionneuse en lecture seule (pas d'édition/export SEG-Y) :** Vos fichiers sismiques d'origine ne sont jamais modifiés sur le disque. Les modifications dans *En-têtes / Structure* (`Appliquer les modifications d'en-tête`), l'AGC et les filtres passe-bande s'appliquent uniquement en mémoire pour l'affichage et le CQ.
- **Pas de pointé d'horizons, d'interprétation de failles ni d'affichage de diagraphies :** Pour une interprétation structurale complète et le calage puits-sismique, utilisez une suite d'interprétation dédiée après un contrôle qualité rapide ici.
- **Codes d'échantillons SEG-Y anciens `4`, `7` et `15` :** Le format virgule fixe avec gain (`4`) et les formats entiers 24 bits (`7`, `15`) ne sont pas pris en charge. Tous les formats standard Rev 1 et Rev 2 (`1`, `2`, `3`, `5`, `6`, `8`, `9`, `10`, `11`, `12`, `16`) sont pris en charge en Big-endian comme en Little-endian.
- **Traces de longueur variable et nombre indéterminé d'en-têtes textuels étendus (`-1`) :** Les fichiers SEG-Y à longueur de trace variable (`fixed_length_flag = 0`) ou avec un nombre non spécifié d'en-têtes textuels étendus (`-1` terminé par `((SEG: EndText))`) ne sont pas encore pris en charge.
- **Vitesse des coupes temps sur un SEG-Y distant :** Comme le format SEG-Y stocke les traces séquentiellement, la lecture d'une coupe temps horizontale via SSH ou S3 sollicite chaque trace du cube. Pour un tranchage temps interactif rapide sur le réseau, convertissez ou stockez les cubes en **Zarr** ou **MDIO**.
- **Export PNG interactif :** Utilisez l'outil de capture d'écran de votre système d'exploitation (ou l'option CLI `--screenshot` pour les flux de travail automatisés).
