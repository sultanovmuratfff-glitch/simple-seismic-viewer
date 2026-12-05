# 从源码构建

Simple Seismic Viewer 是一个标准的 Cargo 工作空间（Rust 2021 edition）。

## 前置依赖

- **Rust 工具链：** 通过 [rustup](https://rustup.rs/) 安装（推荐使用稳定版 Rust 1.85+）。
- **C/C++ 构建工具**（`zarrs` 中的 `zfp` 压缩编解码器所需）：
  - **macOS：** `xcode-select --install` 与 `cmake`（`brew install cmake`）
  - **Linux (Debian/Ubuntu)：** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows：** Visual Studio Build Tools（C++ 桌面开发工作负载）+ `cmake`

## 构建与运行

```bash
cargo build --release --locked
cargo run --release
```

## 验证命令

在提交 Pull Request 之前，请运行以下全部检查：

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## 本地预览文档

文档使用 **MkDocs Material** 构建。辅助脚本会自动创建独立的 `.venv-docs` 环境并在 `4400` 端口启动本地预览服务：

```bash
make docs-serve
# 或：
./scripts/serve-docs.sh
```

运行严格模式构建检查（若存在失效链接或导航配置错误将会报错）：

```bash
make docs-build
```

## 从 `ViscopuppyViewer` 迁移

如果您之前运行过旧版 `ViscopuppyViewer`，Simple Seismic Viewer 会在首次启动时自动执行一次无损迁移，将 `config_v2.txt`、`profiles.json`、磁盘缓存以及操作系统钥匙串中的凭据迁移至新位置。
