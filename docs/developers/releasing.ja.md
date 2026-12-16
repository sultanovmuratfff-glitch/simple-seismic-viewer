# GitHub リリースチェックリスト

このプロジェクトは現在、活発な開発中にローカル Gitea を使用しています。GitHub + GitHub Pages へ一般公開する際は、以下のチェックリストを完了してください:

## 1. パブリック GitHub リポジトリを作成

- `https://github.com/<github-user>/simple-seismic-viewer` を作成します（MIT License）。
- リポジトリトピックを追加します: `seismic`, `segy`, `geophysics`, `hpc`, `rust`, `zarr`, `mdio`, `visualization`。
- **Settings → General → Social preview** に 1280×640 の **Social Preview** 画像をアップロードします。

## 2. 4 箇所の URL を更新

1. **`mkdocs.yml`**（ファイル先頭）:
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**: `pub const DOCS_URL` を `https://<github-user>.github.io/simple-seismic-viewer/` に更新します。
3. **`Cargo.toml`**: `repository` を更新し、`homepage` と `documentation` を追加します。
4. **ドキュメントと README のリンク**: `README.md`、`docs/get-started/install.md`、`docs/help/support.md`、`docs/developers/changelog.md` 内の `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` を公開 GitHub URL に置換し、`README.md` に CI / Release / Docs バッジを追加します。

## 3. GitHub Pages を有効化して初回リリースを公開

- GitHub の **Settings → Pages** で **Source** を **GitHub Actions** に設定します（`.github/workflows/docs.yml` は MkDocs Material 用に設定済みです）。
- `main` をプッシュして `v0.3.0` タグを打つと、`.github/workflows/release.yml`（macOS `.dmg`、Linux `.tar.gz`、Windows `.zip`）が起動します。

## 4. ポートフォリオ・学術向け追加項目（任意）

- `CITATION.cff` を追加し、永続的な DOI バッジのためにリポジトリを **Zenodo** と連携します。
- 再現可能な初回インライン表示時間とピーク RAM 使用量（ローカル SSD vs S3 vs SSH 踏み台）をまとめた **Benchmarks** ページを追加します。
- README / LinkedIn / 履歴書向けに 60〜90 秒のウォークスルー動画を録画します。
