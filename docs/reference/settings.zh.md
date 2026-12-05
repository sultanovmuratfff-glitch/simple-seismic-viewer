# 设置：缓存、存储与网络

点击左侧边栏底部的齿轮图标、通过 **工具 → 缓存与存储...**，或点击状态栏右下角的缓存读数，即可打开 **缓存与存储** 设置窗口。

## 内存与磁盘缓存

最近查看的切片会缓存在内存和磁盘中，以便回退翻看或重新打开工区时瞬间响应，避免重复的网络传输。

| 设置项 | 默认值 | 范围 | 控制内容 |
| :--- | :---: | :---: | :--- |
| **内存缓存预算（RAM Cache Budget）** | `1 GB` | `64 MB – 8 GB` | 为最近查看的 2D 切片保留的内存空间。如果您经常浏览大型 4D 序列或多个联动窗口，可适当调大。 |
| **磁盘缓存预算（Disk Cache Budget）** | `10 GB` | `最高 100 GB` | 用于存放不规则工区几何索引（`.idx`）和远程数据块缓存的本地磁盘空间。 |
| **清空内存缓存 / 清空磁盘缓存** | — | — | 立即释放缓存的切片和索引，绝不触碰原始地震数据文件。 |

## 本地存储访问模式

在 **本地 I/O 后端** 下，您可以选择本地文件的读取方式：

- **`Auto`** *（推荐）* — 在本地 SSD 上自动选用高速直接内存映射访问，在共享集群文件系统（Lustre / NFS）上自动切换为网络友好的分块读取。
- **`Mmap`** — 最适合高速本地 NVMe / SSD 硬盘。
- **`Pread`** — 如果在共享网络存储（Lustre、GPFS 或 NFS）上浏览感觉卡顿，请切换至此模式。

## 几何索引管理（`.idx`）

对于大型不规则 SEG-Y 工区（超过 50,000 道且存在缺道或非矩形边界），**缓存与存储** 窗口会列出每个已加载的数据体及其观测系统状态：

- 点击 **构建 .idx** 可一次性扫描道头，并将紧凑的几何索引保存至本地磁盘缓存。
- 您可以随时查看进度或取消索引构建，界面不会卡死。
- 构建完成后，再次打开同一工区（即使通过 SSH 或 S3）将立即复用已缓存的索引。

## 设置与缓存文件的存储位置

=== "macOS"

    - **工作区与 SEG-Y 道头设置：** `~/Library/Application Support/SimpleSeismicViewer/config_v2.txt`
    - **已保存的远程配置（非敏感元数据）：** `~/Library/Application Support/SimpleSeismicViewer/profiles.json`
    - **凭据密钥（S3/GCS 密钥）：** macOS **钥匙串（Keychain）**
    - **磁盘缓存与 `.idx` 索引：** `~/Library/Caches/SimpleSeismicViewer/`

=== "Windows"

    - **工作区与 SEG-Y 道头设置：** `%APPDATA%\SimpleSeismicViewer\config_v2.txt`
    - **已保存的远程配置（非敏感元数据）：** `%APPDATA%\SimpleSeismicViewer\profiles.json`
    - **凭据密钥（S3/GCS 密钥）：** **Windows 凭据管理器（Credential Manager）**
    - **磁盘缓存与 `.idx` 索引：** `%LOCALAPPDATA%\SimpleSeismicViewer\cache\`

=== "Linux"

    - **工作区与 SEG-Y 道头设置：** `~/.config/SimpleSeismicViewer/config_v2.txt`
    - **已保存的远程配置（非敏感元数据）：** `~/.config/SimpleSeismicViewer/profiles.json`
    - **凭据密钥（S3/GCS 密钥）：** **Linux Secret Service**（GNOME Keyring / KWallet）
    - **磁盘缓存与 `.idx` 索引：** `~/.cache/SimpleSeismicViewer/`
