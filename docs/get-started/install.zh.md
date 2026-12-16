# 安装 Simple Seismic Viewer

Simple Seismic Viewer 以单一独立应用程序的形式发布，支持 **macOS**、**Windows** 与 **Linux** —— 无需配置 Python 环境，无需数据库，也无需在集群服务器端安装任何组件。

请前往 [发行版页面](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) 下载适用于您操作系统的最新安装包。

=== "macOS"

    1. 下载适用于您 Mac 架构的 `.dmg` 磁盘映像：
       - **Apple Silicon（M1 / M2 / M3 / M4）：** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac：** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **通用版本（Universal）：** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. 双击 `.dmg` 文件，将 **Simple Seismic Viewer.app** 拖入 **应用程序（Applications）** 文件夹。
    3. 从“应用程序”或聚焦搜索（Spotlight）启动 **Simple Seismic Viewer**。

    !!! note "首次启动时的 macOS Gatekeeper 提示"
        由于发行版构建尚未经过 Apple 公证，macOS 可能会提示 *“无法打开 Simple Seismic Viewer，因为无法验证开发者”*。

        只需手动放行一次（此后 macOS 会记住您的选择）：

        - **方式 A（访达 / Finder）：** 在 **应用程序** 中右键点击 **Simple Seismic Viewer.app** → 选择 **打开** → 在弹出的对话框中点击 **打开**。
        - **方式 B（终端 / Terminal）：**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. 从 **发行版页面** 下载 `SimpleSeismicViewer-<version>-windows-x86_64.zip`。
    2. 右键点击 `.zip` 文件 → **全部解压缩...**，并选择任意目录（例如 `C:\Tools\SimpleSeismicViewer`）。
    3. 双击 `simple-seismic-viewer.exe` 即可运行。

    !!! tip "Windows SmartScreen 提示"
        若首次运行时 Windows Defender SmartScreen 弹出确认提示，请点击 **更多信息** → **仍要运行**。

=== "Linux"

    1. 下载 `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz`（ARM 架构工作站请下载 `linux-arm64.tar.gz`）。
    2. 解压并运行：
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. （可选）将可执行文件移动到您的 `PATH` 目录中：
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## 系统要求

- **操作系统：** macOS 12+、Windows 10/11（64 位）或任意现代 Linux 桌面环境（X11 或 Wayland，需支持 OpenGL 3.3+）。
- **内存：** 4 GB RAM 即可流畅运行 —— 即使是 100 GB 以上的大型工区也不例外，因为程序仅按需加载您当前查看的切片。
- **HPC 集群访问：** 本地安装标准 OpenSSH（`ssh`）客户端即可（macOS、Windows 10/11 和 Linux 均已内置）。

## 下一步

准备好打开您的第一个地震数据体了吗？请继续阅读 [5 分钟上手您的第一个工区](first-survey.md)。

!!! info "从源码构建"
    如果您希望自行编译本应用，请参阅 [从源码构建](../developers/build-from-source.md)。
