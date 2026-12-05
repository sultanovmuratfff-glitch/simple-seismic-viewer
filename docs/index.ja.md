---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
<strong>2D・3D・4D 地震探査データ</strong>をノートPC、HPC クラスタ、クラウドストレージ上で数秒以内に開き、探索・比較できます。
</p>

<div class="ssv-hero-actions" markdown>
[ダウンロードとインストール](get-started/install.md){ .md-button .md-button--primary }
[5 分で始める最初のサーベイ](get-started/first-survey.md){ .md-button }
</div>

![Simple Seismic Viewer 3D キューブ探索](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **大容量データも待ち時間なし**

    ---

    100 GB を超えるサーベイも即座に開けます。現在表示しているスライスだけをディスクまたはネットワークから読み込みます。

    [:octicons-arrow-right-24: 対応フォーマット](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **クラスタやクラウドをコピー不要で参照**

    ---

    テラバイト級のデータをノート PC へダウンロードすることなく、HPC クラスタやクラウドストレージ上のサーベイを直接参照できます。

    [:octicons-arrow-right-24: HPC クラスタ上のデータを表示](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **比較・アニメーション・QC を数秒で**

    ---

    2 つの処理ランをスワイプ比較し、FWI/RTM イテレーションの 4D 変化を確認し、任意のトレースの波形とスペクトルを検査できます。

    [:octicons-arrow-right-24: 2 つの処理ランを比較](workflows/compare-runs.md)

</div>

## 対象ユーザー

- **地震データ処理担当者:** クラスタ上で直接マイグレーション結果、ノイズ除去テスト、サーベイジオメトリを確認。
- **イメージング・FWI 研究者:** 速度モデル更新や波動場のイテレーション間の変化を 4D で追跡。
- **解釈担当者:** 重量級の解釈ソフトウェアへ読み込む前に、納品された SEG-Y データの迅速な QC を実施。
- **学生・教育関係者:** macOS、Windows、Linux 上でオープンな地震探査データセットを探索。

## 対応環境・フォーマット

- **地震データ形式:** SEG-Y、Zarr、MDIO — [フォーマットと SEG-Y ヘッダバイト](reference/formats-segy.md) を参照
- **ローカルおよび共有ストレージ:** ノート PC ドライブ、外付け SSD、クラスタファイルシステム (Lustre、NFS)
- **リモートクラスタ:** 直接 SSH / SFTP アクセス — [HPC クラスタ上のデータを表示](workflows/hpc-cluster.md) を参照
- **クラウドストレージ:** Amazon S3、Yandex Cloud、Google Cloud Storage、HTTPS — [クラウドストレージからデータを開く](workflows/cloud-storage.md) を参照
