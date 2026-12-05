# Confidentialité et sécurité des données

Les données sismiques sont souvent propriétaires et confidentielles. Simple Seismic Viewer est conçu pour garder vos données en sécurité et sous votre contrôle.

## Accès en lecture seule à vos données sismiques

- **Vos fichiers d'origine ne sont jamais modifiés.** Simple Seismic Viewer ouvre les jeux de données locaux, SSH, S3, GCS et HTTP strictement en lecture seule.
- Toutes les modifications d'affichage — palettes de couleurs, écrêtage, AGC, filtres passe-bande, volumes dérivés Différence/Norme, et même **Appliquer les modifications d'en-tête** dans *En-têtes / Structure* — résident uniquement en mémoire pendant votre session et ne sont jamais réécrites dans vos fichiers `.sgy`, Zarr ou MDIO.

## Aucune télémétrie, aucun intermédiaire cloud

- Simple Seismic Viewer ne comporte **aucune analytique, aucune télémétrie et aucune connexion d'arrière-plan**.
- Toutes les connexions distantes (SSH/SFTP, S3, Yandex Cloud, GCS, HTTPS) vont **directement** de votre machine vers votre cluster ou votre bucket de stockage — rien ne transite par un service tiers.

## Stockage des identifiants

- **SSH :** Utilise le client `ssh` standard de votre système, `~/.ssh/config` et `ssh-agent`. Simple Seismic Viewer ne copie ni ne stocke jamais vos clés privées SSH.
- **S3 / Yandex Cloud / GCS :** Les métadonnées de connexion (URI du bucket, région, point de terminaison, nom du profil) sont enregistrées dans `profiles.json`. **Les clés secrètes et jetons ne sont jamais écrits dans des fichiers en texte clair** — ils sont stockés dans le gestionnaire de secrets natif de votre système d'exploitation :
  - **macOS :** Trousseau macOS (Keychain)
  - **Windows :** Gestionnaire d'informations d'identification Windows
  - **Linux :** Secret Service (GNOME Keyring / KWallet)

## Contenu du cache local

- Le **cache disque** conserve les index de géométrie (`.idx`) et les blocs distants récemment lus afin que le retour sur des coupes déjà vues soit instantané.
- Si vous travaillez sur un poste partagé ou devez effacer les blocs mis en cache d'une étude confidentielle, ouvrez **Outils → Cache et stockage...** et cliquez sur **Vider le disque** (ou supprimez le répertoire de cache indiqué dans [Paramètres](../reference/settings.md)).
