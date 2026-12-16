<p align="center">
  <img src="assets/logo-badge.png" alt="Simple Seismic Viewer ロゴ" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>日本語</strong> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  <strong>2D・3D・4D 地震探査データ</strong>をノートPC、HPC クラスタ、クラウドストレージ上で数秒以内に開き、探索・比較できます。
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Releases" /></a>
  <a href="docs/index.ja.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="Documentation" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Platforms" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Simple Seismic Viewer 3D 地震データ探索" width="920" />
</p>

## Simple Seismic Viewer を選ぶ理由

地震キューブを確認するために、次のような手間をかける必要はありません。

- 数本のインラインやヘッダジオメトリを確認するためだけに、**クラスタからテラバイト級のデータをコピーする**こと。
- マイグレーションのテスト結果を見るためだけに、VPN 越しに**遅延の大きい VNC / X11 セッションと格闘する**こと。
- 2 つの処理ランを比較するためだけに、**重量級の解釈ソフトウェアを起動したり**（あるいは使い捨ての Python スクリプトを書いたり）すること。

Simple Seismic Viewer は、100 GB を超える大規模サーベイを即座に開ける軽量な単体デスクトップアプリです。表示しているスライスだけを読み込み、元ファイルは一切変更しません。

## 主な特長

- **大規模サーベイを即座に開く:** **SEG-Y**、**Zarr**、**MDIO** のフォルダをそのまま参照できます。ビッグエンディアン/リトルエンディアンの自動判定とワンクリックのジオメトリバイト自動検出により、非標準仕様の SEG-Y データもスムーズに扱えます。
- **HPC クラスタやクラウドストレージ上で直接作業:** 普段お使いの `~/.ssh/config`、踏み台ホスト、2FA を使って **SSH** 接続できるほか、OS キーチェーンによる安全な認証情報管理で **Amazon S3**、**Yandex Cloud**、**Google Cloud Storage**、**HTTPS** バケットを直接開けます。

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="リモート接続ハブ" width="880" />
</p>

- **2 つの処理ランを比較:** 並列ビューポートをリンクして同期表示したり、ドラッグ可能な **スワイプカーテン**、**ウィグル / カラー重ね合わせ**、**アルファ**、**チェッカーボード** でレイヤーをブレンドしたり、**差分 (`A − B`)** や **ノルム** ボリュームをその場で計算したりできます。

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="並列リンク比較ワークスペース" width="880" />
</p>

- **4D 変化と実行中クラスタジョブの監視:** 連続する 3D キューブ（FWI 速度更新、RTM イテレーション、4D ヴィンテージなど）を、カラーバー固定と **ライブ** フォルダ監視を備えた滑らかな **4D アニメーション** として再生できます。

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="3D カットアウェイ表示での 60 イテレーション 4D 地震アニメーション" width="880" />
</p>

- **高速な地震 QC とヘッダ検査:** 任意の地震トレースをクリックして **1D 波形**、**FFT スペクトル**、**AGC**、**Ormsby バンドパスフィルタ** を適用可能。**ルーラー** で距離と走時を計測し、EBCDIC / バイナリ / トレースヘッダを確認しながら、ライブプレビュー付きで **ジオメトリとバイト順** を調整できます。

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="ヘッダおよびジオメトリインスペクタ" width="880" />
</p>

- **フォルダごとに最大 15 個の永続ワークスペース:** ローカル・リモートの各プロジェクトフォルダごとにカスタムの `N × M` グリッドを自動保存して整理できます。

## 5 分で試す

1. [Releases](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) から **macOS** (`.dmg`)、**Windows** (`.zip`)、または **Linux** (`.tar.gz`) 向けパッケージをダウンロードします。詳細は [インストール](docs/get-started/install.ja.md) を参照してください。
2. **プロジェクトフォルダを開く:** ローカルフォルダは `Cmd+O` / `Ctrl+O`、SSH クラスタやクラウドバケットは `Cmd+Shift+O` / `Ctrl+Shift+O` を押すか、ウィンドウへフォルダをドラッグ＆ドロップします。
3. **サーベイをビューポートへドラッグ** し、インライン、クロスライン、タイムスライスを切り替えたり、**3D** 表示に切り替えたりできます。

ステップバイステップの手順は [5 分で始める最初のサーベイ](docs/get-started/first-survey.ja.md) をご覧ください。

## 対応環境・フォーマット

- **地震データ形式:** SEG-Y（ビッグ/リトルエンディアン、カスタムヘッダバイト対応）、Zarr、MDIO — [詳細](docs/reference/formats-segy.ja.md)
- **ローカルおよび共有ストレージ:** ノート PC ストレージ、外付け SSD、Lustre / NFS
- **リモートクラスタ:** 直接 SSH / SFTP 接続 — [ガイド](docs/workflows/hpc-cluster.ja.md)
- **クラウドストレージ:** Amazon S3、Yandex Cloud、Google Cloud Storage、HTTPS — [ガイド](docs/workflows/cloud-storage.ja.md)

## ドキュメント

- [はじめに](docs/get-started/install.ja.md) — インストール、5 分チュートリアル、インターフェースツアー
- [ワークフロー](docs/workflows/segy-geometry.ja.md) — SEG-Y ヘッダバイト修正、HPC SSH、クラウド、処理ラン比較、4D ライブ、トレース QC
- [リファレンス](docs/reference/formats-segy.ja.md) — フォーマット、SEG-Y バイト位置、設定、キーボード＆トラックパッドショートカット、用語集
- [ヘルプ](docs/help/troubleshooting.ja.md) — トラブルシューティング＆FAQ、プライバシーとデータセキュリティ

ポート `4400` でドキュメントサイト全体をローカルプレビューできます:

```bash
make docs-serve
# または: ./scripts/serve-docs.sh
```

## 開発者向け情報

Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`) で構築されています。[アーキテクチャ](docs/developers/architecture.ja.md)、[ソースからのビルド](docs/developers/build-from-source.ja.md)、および [コントリビューションガイド](docs/developers/contributing.ja.md) をご覧ください。

## データクレジットとライセンス

- チュートリアルおよびショーケースで参照しているオープン地震データセット: **Netherlands Offshore F3 Block**（dGB Earth Sciences / NLOG, CC BY-SA）および **Volve**（Equinor および旧 Volve ライセンスパートナー、Equinor Open Data Licence）。
- Simple Seismic Viewer は [MIT License](LICENSE) の下で公開されています。
