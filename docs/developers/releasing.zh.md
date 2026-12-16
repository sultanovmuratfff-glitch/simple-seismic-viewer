# GitHub 发布清单

本项目在积极开发阶段当前托管于本地 Gitea。在公开发布到 GitHub 及 GitHub Pages 时，请按以下清单逐步完成：

## 1. 创建公开 GitHub 仓库

- 创建 `https://github.com/<github-user>/simple-seismic-viewer`（MIT 许可证）。
- 添加仓库主题标签（Topics）：`seismic`、`segy`、`geophysics`、`hpc`、`rust`、`zarr`、`mdio`、`visualization`。
- 在 **Settings → General → Social preview** 上传一张 1280×640 的 **Social Preview** 预览图。

## 2. 更新 4 处 URL 配置

1. **`mkdocs.yml`**（文件顶部）：
   - `site_url: https://<github-user>.github.io/simple-seismic-viewer/`
   - `repo_name: <github-user>/simple-seismic-viewer`
   - `repo_url: https://github.com/<github-user>/simple-seismic-viewer`
   - `edit_uri: edit/main/docs/`
2. **`src/app.rs`**：将 `pub const DOCS_URL` 更新为 `https://<github-user>.github.io/simple-seismic-viewer/`。
3. **`Cargo.toml`**：更新 `repository`，并补充 `homepage` 与 `documentation` 字段。
4. **文档与 README 链接**：将 `README.md`、`docs/get-started/install.md`、`docs/help/support.md` 以及 `docs/developers/changelog.md` 中的 `https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer` 替换为公开 GitHub 仓库地址，并在 `README.md` 中添加 CI / Release / Docs 徽章。

## 3. 启用 GitHub Pages 并发布首个发行版

- 在 GitHub 的 **Settings → Pages** 中，将 **Source** 设为 **GitHub Actions**（`.github/workflows/docs.yml` 已针对 MkDocs Material 完成配置）。
- 推送 `main` 分支并打上 `v0.3.0` 标签，触发 `.github/workflows/release.yml` 构建各平台发行包（macOS `.dmg`、Linux `.tar.gz`、Windows `.zip`）。

## 4. 作品集与学术展示扩展（可选）

- 添加 `CITATION.cff` 并将仓库关联至 **Zenodo**，以获取永久 DOI 引用徽章。
- 新增 **性能基准（Benchmarks）** 页面，提供可复现的首条主测线加载耗时与峰值内存占用数据（本地 SSD vs S3 vs SSH 跳板机）。
- 录制一段 60–90 秒的功能演示视频，用于 README / LinkedIn / 个人简历展示。
