# ソースからのビルド

Simple Seismic Viewer は標準的な Cargo ワークスペース（Rust 2021 エディション）です。

## 前提条件

- **Rust ツールチェーン:** [rustup](https://rustup.rs/) 経由でインストールしてください（安定版 Rust 1.85 以上を推奨）。
- **C/C++ ビルドツール**（`zarrs` 内の `zfp` 圧縮コーデックに必要）:
  - **macOS:** `xcode-select --install` および `cmake`（`brew install cmake`）
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools（C++ ワークロード）+ `cmake`

## ビルドと実行

```bash
cargo build --release --locked
cargo run --release
```

## 検証コマンド

プルリクエストを提出する前にすべてのチェックを実行してください:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## ドキュメントのローカルプレビュー

ドキュメントは **MkDocs Material** でビルドされます。ヘルパースクリプトが独立した `.venv-docs` を自動構築し、ポート `4400` で配信します:

```bash
make docs-serve
# または:
./scripts/serve-docs.sh
```

厳密なビルドチェック（リンク切れやナビゲーションエラーで失敗）を実行するには:

```bash
make docs-build
```

## `ViscopuppyViewer` からの移行

以前のレガシーな `ViscopuppyViewer` ビルドを使用していた場合、Simple Seismic Viewer は初回起動時に `config_v2.txt`、`profiles.json`、ディスクキャッシュ、および OS キーチェーンの秘密情報を非破壊で一度だけ自動移行します。
