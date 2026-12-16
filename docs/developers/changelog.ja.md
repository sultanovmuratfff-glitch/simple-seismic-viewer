# 変更履歴

ユーザーに影響する主な変更点、リリース、修正はすべて [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) および [Semantic Versioning](https://semver.org/) に従って [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md) で管理されています。

## 最近のハイライト (Unreleased)

- **スマート SEG-Y 読み込み:** ビッグエンディアン / リトルエンディアンの自動検出、Rev 1 & Rev 2 サンプル形式の完全デコード、拡張テキストファイルヘッダ、ライブプレビュー付きの設定可能なヘッダバイト位置、ワンクリックのジオメトリ自動検出バナー、およびファイル別 / フォルダ別設定永続化。
- **UI/UX モダナイズとリブランディング:** **Simple Seismic Viewer** へリブランドし、統一された Phosphor アイコンシステム、カスタムの Stratified Subsurface Slice アプリアイコン、整理された空状態表示、単一行ナビゲーションの MkDocs Material ドキュメントを導入。
- **HPC SSH/SFTP およびクラウドストレージ:** `~/.ssh/config`（`ProxyJump`、`ControlMaster`、2FA）対応の統一 VS Code 風リモート接続ハブ、S3 / Yandex Cloud / GCS / HTTPS、OS キーチェーンによる秘密情報保存、Zarr v2/v3 + MDIO v0/v1（ZFP を含む）ストリーミング。
- **4D アニメーションとマルチレイヤーブレンド:** **ライブ** フォルダ監視付き 4D イテレーションスクラバー、スワイプカーテン / ウィグル＋カラー / チェッカーボード / アルファブレンド、およびオンザフライ差分 / ノルムボリューム。
