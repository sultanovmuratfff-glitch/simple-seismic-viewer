# Ouvrir des données depuis le stockage cloud

Simple Seismic Viewer lit en flux continu les études SEG-Y, Zarr et MDIO directement depuis **Amazon S3**, **Yandex Object Storage**, **MinIO / serveurs compatibles S3**, **Google Cloud Storage** et les buckets **HTTPS** — sans télécharger les jeux de données complets sur votre ordinateur.

Ouvrez les **Connexions distantes** via **Fichier → Se connecter à distance...** (++cmd+shift+o++ sur macOS, ++ctrl+shift+o++ sur Windows/Linux) ou cliquez sur la pastille **Distant** en bas à gauche de la barre d'état.

![Centre de connexions distantes](../assets/remote-palette.png)

## Se connecter selon le fournisseur

=== "Amazon S3"

    1. Sélectionnez **S3 / compatible S3**.
    2. Saisissez le chemin de votre bucket, par ex. `s3://my-seismic-bucket/north_sea/`.
    3. Définissez la **Région** (par exemple `eu-west-1` ou `us-east-1`). Laissez l'**URL du point de terminaison** vide pour AWS S3 standard.
    4. Identifiants :
       - Laissez **Access Key ID** et **Clé secrète** vides pour utiliser automatiquement votre `~/.aws/credentials` existant ou vos variables d'environnement (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`), **ou**
       - Saisissez les clés directement — les secrets sont stockés en sécurité dans le **trousseau de votre OS** (Trousseau macOS, Gestionnaire d'informations d'identification Windows, Secret Service Linux), jamais en texte clair.
    5. Cliquez sur **Parcourir les dossiers...** pour inspecter le préfixe du bucket, ou cliquez sur **Connecter**.

    !!! tip "Politique IAM minimale en lecture seule pour AWS S3"
        Simple Seismic Viewer lit uniquement les données et ne modifie jamais les objets de votre bucket. Accordez le périmètre minimal en lecture seule :
        ```json
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": ["s3:ListBucket"],
              "Resource": "arn:aws:s3:::my-seismic-bucket",
              "Condition": { "StringLike": { "s3:prefix": ["north_sea/*"] } }
            },
            {
              "Effect": "Allow",
              "Action": ["s3:GetObject"],
              "Resource": "arn:aws:s3:::my-seismic-bucket/north_sea/*"
            }
          ]
        }
        ```

=== "Yandex Cloud"

    1. Sélectionnez **S3 / compatible S3**.
    2. Saisissez l'URI de votre bucket : `s3://my-bucket/surveys/`.
    3. Définissez l'**URL du point de terminaison** sur `https://storage.yandexcloud.net` et la **Région** sur `ru-central1`.
    4. Créez une clé d'accès statique pour un compte de service doté du rôle `storage.viewer` (lecture seule) dans la console Yandex Cloud, puis saisissez **Access Key ID** et **Clé secrète** (enregistrés dans le trousseau du système).
    5. Cliquez sur **Parcourir les dossiers...** ou **Connecter**.

=== "MinIO / S3 auto-hébergé"

    1. Sélectionnez **S3 / compatible S3**.
    2. Saisissez `s3://my-bucket/prefix/` et l'**URL du point de terminaison** de votre serveur (par exemple `http://10.0.0.15:9000` ou `https://s3.internal.company.com`).
    3. Les URL de type path-style sont sélectionnées automatiquement pour les adresses IP/localhost ; n'activez **S3 virtual-hosted** que si votre serveur utilise des sous-domaines par bucket.
    4. Saisissez votre clé d'accès et votre clé secrète, puis cliquez sur **Connecter**.

=== "Google Cloud Storage (GCS)"

    1. Sélectionnez **Google Cloud Storage (GCS)**.
    2. Saisissez l'URI de votre bucket : `gs://my-seismic-bucket/surveys/`.
    3. Authentification :
       - Laissez le champ de compte de service vide pour utiliser **Application Default Credentials (ADC)** via `gcloud auth application-default login`, **ou**
       - Indiquez un fichier JSON de compte de service en lecture seule (`roles/storage.objectViewer`).
    4. Cliquez sur **Parcourir les dossiers...** ou **Connecter**.

=== "HTTPS (Public / Pré-signé)"

    1. Sélectionnez **HTTP(S)**.
    2. Saisissez l'URL de base d'un répertoire ou d'un dépôt Zarr/MDIO (par ex. `https://data.example.org/seismic/f3.zarr/`).
    3. Cliquez sur **Connecter**.

## Profils enregistrés et persistance des espaces de travail

- Cliquez sur **Enregistrer le profil** pour mémoriser une connexion dans **Connexions distantes**. Vous pourrez vous reconnecter ensuite avec ++up++ / ++down++ et ++enter++.
- Chaque dossier distant dispose de son propre jeu sauvegardé de **15 espaces de travail**, exactement comme un dossier local.

## En cas de problème

- **`403 Forbidden` ou `AccessDenied` :** Vérifiez que votre politique IAM autorise à la fois `ListBucket` (pour découvrir les fichiers du dossier) et `GetObject` (pour lire les coupes).
- **`SignatureDoesNotMatch` sur S3 / Yandex Cloud :** Vérifiez que la **Région** correspond au bucket (`ru-central1` pour Yandex Cloud) et qu'il n'y a pas d'espaces superflus dans la clé secrète.
- **Coupes temps lentes sur un SEG-Y dans le cloud :** Le format SEG-Y stocke les traces séquentiellement, si bien qu'une coupe temps nécessite de lire de petites plages dans de nombreuses traces. Pour une exploration cloud interactive sur les 3 axes (Inline, Crossline et Coupe temps), les dépôts **Zarr** ou **MDIO** sont nettement plus rapides.
