# Dépannage et FAQ

Réponses aux questions les plus fréquentes lors de l'ouverture de fichiers SEG-Y, de la connexion à des clusters HPC ou de la lecture de buckets cloud.

## Ouverture de fichiers et géométrie SEG-Y

### Mon SEG-Y 3D s'est ouvert comme une ligne 2D ou semble mélangé
Le plus souvent, votre fichier stocke les numéros d'**Inline** et de **Crossline** en dehors des octets standard Rev 1 (`189` et `193`) :

1. Vérifiez si la bannière bleue d'auto-détection apparaît en haut de l'espace de travail — si c'est le cas, cliquez sur **Utiliser ceux-ci**.
2. Sinon, ouvrez **En-têtes / Structure → Géométrie et ordre des octets**, cliquez sur **Détecter automatiquement**, ou saisissez les numéros d'octets indiqués dans votre en-tête EBCDIC / rapport de traitement et vérifiez l'aperçu en direct avant de cliquer sur **Appliquer et rouvrir**.
3. Si votre fichier utilise des en-têtes inline/crossline sur 2 octets (`int16`), dépliez **Avancé** et passez le type de `int32` à `int16`.

Voir [Ouvrir un SEG-Y et corriger sa géométrie](../workflows/segy-geometry.md).

### L'image sismique ressemble à du bruit aléatoire ou à des amplitudes énormes (`1e+38`)
Le fichier est presque certainement en **Little-endian** (ou utilise un format d'échantillon inhabituel). Ouvrez **En-têtes / Structure → Géométrie et ordre des octets** et basculez **Ordre des octets** entre **Big-endian** et **Little-endian**.

### L'ouverture d'un grand SEG-Y irrégulier affiche « Irrégulier (repli 2D) »
Pour garantir une ouverture instantanée sur SSH et dans le cloud, Simple Seismic Viewer n'indexe automatiquement les études irrégulières que jusqu'à 50 000 traces. Pour les cubes irréguliers plus volumineux, ouvrez **Outils → Cache et stockage...** et cliquez sur **Construire .idx** à côté du volume. L'index est construit une seule fois et mis en cache localement sur le disque.

### Pourquoi le bouton `3D` est-il indisponible pour mon jeu de données ?
Les lignes sismiques 2D et les collections CDP uniques ne comportent qu'une seule inline (`nx = 1`) ; elles s'affichent donc en mode 2D. Si votre fichier est réellement un cube 3D, vérifiez **Géométrie et ordre des octets** (voir ci-dessus).

### Puis-je ouvrir un seul fichier SEG-Y sans dossier ?
Simple Seismic Viewer ouvre des **dossiers de projet** afin d'enregistrer proprement vos 15 espaces de travail, séries 4D et paramètres d'en-tête par fichier. Placez votre fichier (ou un lien symbolique vers celui-ci) dans un dossier et ouvrez ou glissez ce dossier dans la fenêtre.

---

## SSH HPC et stockage cloud

### SSH redemande constamment mon mot de passe ou mon code 2FA
Activez le multiplexage SSH (`ControlMaster auto` + `ControlPersist 10m`) dans `~/.ssh/config` et ouvrez une session terminal (`ssh -MNf mycluster`) avant de vous connecter depuis Simple Seismic Viewer. Voir [Visualiser des données sur un cluster HPC](../workflows/hpc-cluster.md).

### S3 / Yandex Cloud renvoie `403 Forbidden` ou `AccessDenied`
Vos identifiants doivent disposer à la fois de **`s3:ListBucket`** (pour lister le dossier) et de **`s3:GetObject`** (pour lire les coupes). Consultez la politique IAM minimale en lecture seule dans [Ouvrir des données depuis le stockage cloud](../workflows/cloud-storage.md).

### S3 renvoie `SignatureDoesNotMatch`
Vérifiez que la **Région** correspond bien à votre bucket (`ru-central1` pour Yandex Object Storage) et qu'il n'y a pas d'espaces en début ou en fin de votre Access Key ou Clé secrète.

### Google Cloud Storage indique que les identifiants sont introuvables
Exécutez `gcloud auth application-default login` sur votre machine pour rendre disponibles les Application Default Credentials (ADC), ou indiquez un fichier JSON de compte de service en lecture seule dans le profil GCS.

### La navigation dans les fichiers locaux sur Lustre / NFS semble lente
Ouvrez **Outils → Cache et stockage...** et passez **Moteur d'E/S local** de `Auto` à **`Pread`**.

---

## Installation et performances

### macOS affiche « Simple Seismic Viewer ne peut pas être ouvert car le développeur ne peut pas être vérifié »
Faites un clic droit sur **Simple Seismic Viewer.app** dans Applications → **Ouvrir** → **Ouvrir**, ou exécutez une fois `xattr -cr "/Applications/Simple Seismic Viewer.app"` dans le Terminal. Voir [Installation](../get-started/install.md).

### La visionneuse utilise trop de RAM ou d'espace disque
Ouvrez **Outils → Cache et stockage...** (ou cliquez sur l'indicateur de cache en bas à droite de la barre d'état) pour réduire les limites de **Budget RAM** ou **Budget disque**, ou cliquez sur **Vider la RAM** / **Vider le disque**.
