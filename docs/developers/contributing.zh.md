# 贡献指南与文档编写规范

欢迎各种形式的贡献 —— 包括缺陷修复、SEG-Y / Zarr 格式支持改进、界面打磨以及文档更新。

## 代码开发流程

1. Fork 本仓库，并从 `main` 分支创建功能分支：
   ```bash
   git checkout -b feat/my-change
   ```
2. 遵循标准的 `rustfmt` 代码格式与 `.editorconfig` 规范。
3. 平台相关代码请使用 `#[cfg(target_os = "...")]` 条件编译隔离，以确保 macOS、Linux 与 Windows 构建均保持通过。
4. 提交 Pull Request 前请运行所有自动化检查：
   ```bash
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets
   ```
5. **切勿提交** 大型地震数据集（`.sgy`、`.segy`、`.zarr`、`.mdio`）、`.idx` 缓存文件或任何凭据密钥。

## 文档写作风格指南

面向用户的页面（`快速开始`、`工作流指南`、`参考手册`、`帮助`）应**面向一线地球物理工作者**编写，而非软件工程师：

- 使用行业专业术语（*主测线*、*联络线*、*时间切片*、*工区*、*处理结果*、*FWI 迭代*）。
- 将底层实现细节（`mmap`、`LRU`、`VPIDX001`、`statsV1`、`CancelToken`）保留在 **开发者指南 → 系统架构** 中。
- 每篇工作流页面应聚焦解决一个具体任务，展示预期结果，提供编号操作步骤，并以 **如果出现异常** 章节收尾。
- 提交前请在本地验证链接与格式：
  ```bash
  make docs-build   # 运行 mkdocs build --strict
  make docs-serve   # 在 http://127.0.0.1:4400/ 实时预览
  ```
- 使用公开真实数据集（F3 Netherlands / Volve）+ 合成 4D 数据，通过 `./scripts/generate-docs-media.sh` 重新生成截图与 GIF（保持 GIF ≤ 3 MB、PNG ≤ 600 KB，并确保状态栏中的文件夹路径整洁）。
