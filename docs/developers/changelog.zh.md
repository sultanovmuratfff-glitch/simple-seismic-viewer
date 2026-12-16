# 更新日志

所有面向用户的重要变更、版本发布与缺陷修复均记录于 [CHANGELOG.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/CHANGELOG.md)，遵循 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) 与 [语义化版本（Semantic Versioning）](https://semver.org/) 规范。

## 近期亮点（未发布）

- **智能 SEG-Y 读取：** 自动识别大端/小端字节序（Big-endian / Little-endian），完整支持 Rev 1 与 Rev 2 采样数据格式解码，支持扩展文本文件头、带实时预览的可配置道头字节偏移、一键自动检测观测系统横幅，以及文件级/文件夹级设置持久化。
- **UI/UX 现代化与品牌升级：** 正式更名为 **Simple Seismic Viewer**，采用统一的 Phosphor 图标体系、定制的“地层剖面切片（Stratified Subsurface Slice）”应用图标、简洁的空状态引导，以及单行导航的 MkDocs Material 文档站。
- **HPC SSH/SFTP 与云端存储：** 统一的 VS Code 风格远程连接中心，支持 `~/.ssh/config`（`ProxyJump`、`ControlMaster`、双因素认证）、S3 / Yandex Cloud / GCS / HTTPS、操作系统钥匙串凭据存储，以及 Zarr v2/v3 + MDIO v0/v1（含 ZFP）流式读取。
- **4D 动画与多图层混合：** 支持 **实时（Live）** 文件夹监控的 4D 迭代时间轴、卷帘对比 / 波形叠加色彩 / 棋盘格 / 透明度混合模式，以及即时计算的差值 / 范数派生数据体。
