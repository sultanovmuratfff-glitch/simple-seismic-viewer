# クラウドストレージからデータを開く

Simple Seismic Viewer は **Amazon S3**、**Yandex Object Storage**、**MinIO / S3 互換サーバー**、**Google Cloud Storage**、および **HTTPS** バケットから SEG-Y、Zarr、MDIO サーベイを直接ストリーミングします。データセット全体をノート PC へダウンロードする必要はありません。

**リモート接続** は **ファイル → リモートに接続...**（macOS は ++cmd+shift+o++、Windows/Linux は ++ctrl+shift+o++）または下部ステータスバー左下の **リモート** ピルから開けます。

![リモート接続ハブ](../assets/remote-palette.png)

## プロバイダ別の接続手順

=== "Amazon S3"

    1. **S3 / S3 互換** を選択します。
    2. バケットパス（例: `s3://my-seismic-bucket/north_sea/`）を入力します。
    3. **リージョン**（例: `eu-west-1` や `us-east-1`）を設定します。標準の AWS S3 では **エンドポイント URL** は空欄のままで構いません。
    4. 認証情報:
       - **アクセスキー ID** と **シークレットキー** を空欄のままにすると、既存の `~/.aws/credentials` や環境変数（`AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`）を自動使用します。**または**
       - キーを直接入力します。シークレットは **OS キーチェーン**（macOS キーチェーン、Windows 資格情報マネージャー、Linux Secret Service）に安全に保存され、平文で保存されることはありません。
    5. **フォルダを参照...** をクリックしてバケットプレフィックスを確認するか、**接続** をクリックします。

    !!! tip "AWS S3 用の最小読み取り専用 IAM ポリシー"
        Simple Seismic Viewer はデータを読み取るだけで、バケット内のオブジェクトを変更することはありません。最小限の読み取り専用権限を付与してください:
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

    1. **S3 / S3 互換** を選択します。
    2. バケット URI（`s3://my-bucket/surveys/`）を入力します。
    3. **エンドポイント URL** に `https://storage.yandexcloud.net`、**リージョン** に `ru-central1` を設定します。
    4. Yandex Cloud コンソールで `storage.viewer` ロール（読み取り専用）を持つサービスアカウントの静的アクセスキーを作成し、**アクセスキー ID** と **シークレットキー** を入力します（OS キーチェーンに保存されます）。
    5. **フォルダを参照...** または **接続** をクリックします。

=== "MinIO / セルフホスト S3"

    1. **S3 / S3 互換** を選択します。
    2. `s3://my-bucket/prefix/` とサーバーの **エンドポイント URL**（例: `http://10.0.0.15:9000` や `https://s3.internal.company.com`）を入力します。
    3. IP アドレスや localhost エンドポイントではパス形式 URL が自動選択されます。サブドメイン形式のバケットを使うサーバーの場合のみ **Virtual-hosted 形式 S3** をオンにしてください。
    4. アクセスキーとシークレットキーを入力し、**接続** をクリックします。

=== "Google Cloud Storage (GCS)"

    1. **Google Cloud Storage (GCS)** を選択します。
    2. バケット URI（`gs://my-seismic-bucket/surveys/`）を入力します。
    3. 認証:
       - サービスアカウント欄を空欄のままにすると、`gcloud auth application-default login` による **Application Default Credentials (ADC)** を使用します。**または**
       - 読み取り専用のサービスアカウント JSON キー（`roles/storage.objectViewer`）を指定します。
    4. **フォルダを参照...** または **接続** をクリックします。

=== "HTTPS（パブリック / 署名付き URL）"

    1. **HTTP(S)** を選択します。
    2. ディレクトリまたは Zarr/MDIO ストアのベース URL（例: `https://data.example.org/seismic/f3.zarr/`）を入力します。
    3. **接続** をクリックします。

## 保存済みプロファイルとワークスペースの永続化

- **プロファイルを保存** をクリックすると、接続情報が **リモート接続** に保存されます。以降は ++up++ / ++down++ と ++enter++ で素早く再接続できます。
- リモートフォルダにもローカルフォルダと同様に、専用の **15 個のワークスペース** が自動保存されます。

## うまくいかない場合

- **`403 Forbidden` または `AccessDenied`:** IAM ポリシーに `ListBucket`（フォルダ内のファイル一覧取得用）と `GetObject`（スライス読み取り用）の両方が含まれているか確認してください。
- **S3 / Yandex Cloud で `SignatureDoesNotMatch`:** **リージョン** がバケットと一致しているか（Yandex Cloud は `ru-central1`）、シークレットキーに余分な空白が入っていないか確認してください。
- **クラウド上の SEG-Y でタイムスライスが遅い:** SEG-Y はトレースを順番に格納しているため、タイムスライスでは多数のトレースから小さな範囲を読み取る必要があります。クラウド上で 3 軸すべて（インライン、クロスライン、タイムスライス）を快適に探索するには、**Zarr** または **MDIO** ストアが大幅に高速です。
