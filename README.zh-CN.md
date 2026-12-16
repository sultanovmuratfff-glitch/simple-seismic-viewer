<p align="center">
  <img src="assets/logo-badge.png" alt="Simple Seismic Viewer 徽标" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.isv.md">Меджусловјанскы</a> · <strong>简体中文</strong> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  数秒内打开、探索并对比 <strong>2D、3D 与 4D 地震数据体</strong> —— 无论位于本地笔记本、HPC 集群还是云端对象存储。
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="发行版" /></a>
  <a href="docs/index.zh.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="用户文档" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="支持平台" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT 许可证" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="Simple Seismic Viewer 3D 地震数据探索" width="920" />
</p>

## 为什么选择 Simple Seismic Viewer

检查一个地震数据体，本不该意味着：

- **从集群拷贝数 TB 数据**，只为查看几条主测线或核对道头观测系统。
- **通过 VPN 忍受卡顿的 VNC / X11 会话**，只为检查一次偏移测试结果。
- **启动庞大的解释工作站软件**（或临时编写 Python 脚本），只为对比两次处理结果。

Simple Seismic Viewer 是一款轻量级桌面应用，可瞬时打开 100 GB 以上的地震数据体 —— 仅按需读取当前查看的切片，且绝不修改原始文件。

## 核心亮点

- **瞬时打开海量数据体：** 直接浏览 **SEG-Y**、**Zarr** 与 **MDIO** 文件夹。自动识别大端/小端字节序（Big/Little-endian），支持一键自动检测非标准 SEG-Y 道头字节位置。
- **直连 HPC 集群与云端存储：** 通过 **SSH** 连接集群（直接复用您的 `~/.ssh/config`、跳板机与双因素认证），或打开 **Amazon S3**、**Yandex Cloud**、**Google Cloud Storage** 与 **HTTPS** 存储桶，凭据安全保存于操作系统钥匙串中。

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="远程连接中心" width="880" />
</p>

- **对比两次处理结果：** 联动并排视口，使用可拖动的 **卷帘对比（Swipe Curtain）**、**波形叠加色彩**、**透明度混合** 或 **棋盘格** 融合图层，或实时计算 **差值（`A − B`）** 与 **范数** 数据体。

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="并排联动对比工作区" width="880" />
</p>

- **实时追踪 4D 演化与集群作业：** 将一系列 3D 数据体（FWI 速度更新、RTM 迭代或时移 4D 数据）转为流畅的 **4D 动画**，支持锁定色标范围与 **实时（Live）** 文件夹监控。

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="3D 剖切视图中的 60 次迭代 4D 地震动画" width="880" />
</p>

- **快速地震道质控与道头检查：** 点击任意地震道即可查看 **1D 波形**、**FFT 频谱**、**AGC** 与 **Ormsby 带通滤波**；使用 **标尺** 测量距离与旅行时；检查 EBCDIC / 二进制头 / 道头并实时预览调整 **观测系统与字节序**。

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="道头与观测系统检查器" width="880" />
</p>

- **每个文件夹支持 15 个持久化工作区：** 自定义 `N × M` 网格布局，自动为每个本地或远程项目文件夹保存。

## 5 分钟快速体验

1. 前往 [发行版页面](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) **下载** 对应平台的安装包：**macOS** (`.dmg`)、**Windows** (`.zip`) 或 **Linux** (`.tar.gz`) —— 详见 [安装指南](docs/get-started/install.zh.md)。
2. **打开项目文件夹：** 按 `Cmd+O` / `Ctrl+O` 打开本地文件夹，按 `Cmd+Shift+O` / `Ctrl+Shift+O` 连接 SSH 集群或云存储桶，或直接将文件夹拖放到窗口中。
3. **将数据体拖入视口**，浏览主测线（Inline）、联络线（Crossline）、时间切片，或切换至 **3D** 视图。

请参阅分步教程 [5 分钟上手您的第一个工区](docs/get-started/first-survey.zh.md)。

## 支持的格式与存储

- **地震数据格式：** SEG-Y（大端与小端、自定义道头字节）、Zarr 与 MDIO —— [详情](docs/reference/formats-segy.zh.md)
- **本地与共享存储：** 笔记本硬盘、外置 SSD、Lustre / NFS
- **远程计算集群：** 直连 SSH / SFTP —— [指南](docs/workflows/hpc-cluster.zh.md)
- **云端对象存储：** Amazon S3、Yandex Cloud、Google Cloud Storage、HTTPS —— [指南](docs/workflows/cloud-storage.zh.md)

## 文档目录

- [快速开始](docs/get-started/install.zh.md) — 安装、5 分钟入门教程与界面导览
- [工作流指南](docs/workflows/segy-geometry.zh.md) — 修复 SEG-Y 道头字节、HPC SSH、云存储、对比处理结果、4D 实时监控、地震道质控
- [参考手册](docs/reference/formats-segy.zh.md) — 数据格式、SEG-Y 字节表、设置、快捷键与触控板手势、术语表
- [帮助与支持](docs/help/troubleshooting.zh.md) — 故障排查与常见问题、隐私与数据安全

在本地 `4400` 端口预览完整文档站点：

```bash
make docs-serve
# 或：./scripts/serve-docs.sh
```

## 开发者指南

基于 Rust 构建（`eframe` / `egui`、`tokio`、`zarrs`、`object_store`、`openssh-sftp-client`）。请参阅 [系统架构](docs/developers/architecture.zh.md)、[从源码构建](docs/developers/build-from-source.zh.md) 与 [贡献指南](CONTRIBUTING.md)。

## 数据致谢与许可证

- 教程与演示中引用的公开地震数据集：**Netherlands Offshore F3 Block**（dGB Earth Sciences / NLOG，CC BY-SA）与 **Volve**（Equinor 及原 Volve 许可合作伙伴，Equinor Open Data Licence）。
- Simple Seismic Viewer 基于 [MIT 许可证](LICENSE) 开源。
