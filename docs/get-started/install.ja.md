# Simple Seismic Viewer のインストール

Simple Seismic Viewer は **macOS**、**Windows**、**Linux** 向けの単体スタンドアロンアプリケーションとして配布されています。Python 環境やデータベース、クラスタ側へのサーバーソフトウェアのインストールは一切不要です。

お使いの OS 向けの最新リリースアーカイブを [Releases ページ](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) からダウンロードしてください。

=== "macOS"

    1. お使いの Mac に合わせた `.dmg` ディスクイメージをダウンロードします:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. `.dmg` をダブルクリックし、**Simple Seismic Viewer.app** を **アプリケーション** フォルダへドラッグします。
    3. アプリケーションフォルダまたは Spotlight から **Simple Seismic Viewer** を起動します。

    !!! note "初回起動時の macOS Gatekeeper 警告について"
        リリースビルドはまだ Apple の公証（Notarization）を受けていないため、macOS で *「“Simple Seismic Viewer”は開発元を検証できないため開けません」* と表示される場合があります。

        初回のみ以下のいずれかの手順で開いてください（以降は macOS が許可を記憶します）:

        - **方法 A（Finder）:** **アプリケーション** 内の **Simple Seismic Viewer.app** を右クリック → **開く** → ダイアログで **開く** をクリック。
        - **方法 B（ターミナル）:**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. **Releases** から `SimpleSeismicViewer-<version>-windows-x86_64.zip` をダウンロードします。
    2. `.zip` ファイルを右クリック → **すべて展開...** を選び、任意のフォルダ（例: `C:\Tools\SimpleSeismicViewer`）へ展開します。
    3. `simple-seismic-viewer.exe` をダブルクリックして起動します。

    !!! tip "Windows SmartScreen"
        初回起動時に Windows Defender SmartScreen の確認画面が表示された場合は、**詳細情報** → **実行** をクリックしてください。

=== "Linux"

    1. `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz`（ARM ワークステーションの場合は `linux-arm64.tar.gz`）をダウンロードします。
    2. 展開して実行します:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. 必要に応じてバイナリを `PATH` の通った場所へ移動します:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## 動作要件

- **OS:** macOS 12 以降、Windows 10/11 (64-bit)、または OpenGL 3.3 以上に対応するモダンな Linux デスクトップ環境 (X11 / Wayland)。
- **メモリ:** 4 GB RAM あれば十分です。表示中のスライスのみを読み込むため、100 GB を超えるサーベイでも軽快に動作します。
- **HPC クラスタ接続時:** 標準の OpenSSH (`ssh`) がインストールされていること（macOS、Windows 10/11、Linux には標準搭載されています）。

## 次のステップ

最初のキューブを開く準備はできましたか？ [5 分で始める最初のサーベイ](first-survey.md) に進みましょう。

!!! info "ソースからのビルド"
    ご自身でアプリケーションをコンパイルしたい場合は、[ソースからのビルド](../developers/build-from-source.md) を参照してください。
