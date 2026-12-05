# 故障排查与常见问题

解答打开 SEG-Y 文件、连接 HPC 集群或读取云存储桶时最常见的问题。

## 打开文件与 SEG-Y 观测系统

### 我的 3D SEG-Y 被识别为 2D 测线，或图像看起来杂乱无章
最常见的原因是您的文件将 **主测线（Inline）** 和 **联络线（Crossline）** 编号存储在标准 Rev 1 字节位置（`189` 和 `193`）之外：

1. 检查工作区顶部的蓝色自动检测横幅 —— 如果出现，请点击 **使用这些设置**。
2. 否则，请打开 **道头 / 结构 → 观测系统与字节序**，点击 **自动检测**，或根据您的 EBCDIC 文本头 / 处理报告手动输入字节位置，并在点击 **应用并重新打开** 前查看实时预览。
3. 如果您的文件使用 2 字节（`int16`）主测线/联络线道头，请展开 **高级设置**，将整数类型从 `int32` 切换为 `int16`。

请参阅 [打开 SEG-Y 并修复观测系统](../workflows/segy-geometry.md)。

### 地震图像看起来像随机噪点，或振幅极大（`1e+38`）
该文件几乎可以确定为 **小端序（Little-endian）**（或使用了非常规采样格式）。请打开 **道头 / 结构 → 观测系统与字节序**，在 **大端序 (Big-endian)** 与 **小端序 (Little-endian)** 之间切换 **字节序**。

### 打开大型不规则 SEG-Y 时显示 “Irregular (2D fallback)”
为了保证通过 SSH 和云端链接瞬时打开文件，Simple Seismic Viewer 仅对不超过 50,000 道的不规则工区执行自动索引。对于更大的不规则数据体，请打开 **工具 → 缓存与存储...**，并点击该数据体旁的 **构建 .idx**。索引只需构建一次，随后会缓存在本地磁盘上。

### 为什么我的数据集无法使用 `3D` 切换按钮？
2D 地震测线和单道集（CDP 道集）仅包含一条主测线（`nx = 1`），因此仅在 2D 模式下显示。如果您的文件实际上是 3D 数据体，请检查 **观测系统与字节序**（见上文）。

### 能否不通过文件夹直接打开单个 SEG-Y 文件？
Simple Seismic Viewer 以 **项目文件夹** 为单位打开数据，以便清晰地保存您的 15 个工作区、4D 序列以及单文件道头设置。请将文件（或其符号链接）放入一个文件夹中，然后打开该文件夹或将其拖放到窗口中。

---

## HPC SSH 与云端存储

### SSH 不断提示输入密码或双因素认证（2FA）验证码
请在 `~/.ssh/config` 中启用 SSH 多路复用（`ControlMaster auto` + `ControlPersist 10m`），并在从 Simple Seismic Viewer 连接前先在终端建立一次持久会话（`ssh -MNf mycluster`）。请参阅 [在 HPC 集群上查看数据](../workflows/hpc-cluster.md)。

### S3 / Yandex Cloud 返回 `403 Forbidden` 或 `AccessDenied`
您的凭据需要同时具备 **`s3:ListBucket`**（用于列出文件夹内容）和 **`s3:GetObject`**（用于流式读取切片）权限。请参阅 [从云端对象存储打开数据](../workflows/cloud-storage.md) 中的最小只读 IAM 策略示例。

### S3 返回 `SignatureDoesNotMatch`
请确认 **区域（Region）** 与您的存储桶匹配（Yandex Object Storage 为 `ru-central1`），并检查 Access Key 或 Secret Key 首尾是否包含多余空格。

### Google Cloud Storage 提示未找到凭据
您可以在本机运行 `gcloud auth application-default login` 以配置应用程序默认凭据（ADC），或者在 GCS 连接配置中指定一个只读服务账号 JSON 密钥文件。

### 浏览 Lustre / NFS 上的本地文件感觉卡顿
请打开 **工具 → 缓存与存储...**，将 **本地 I/O 后端** 从 `自动` 切换为 **`Pread`**。

---

## 安装与性能

### macOS 提示“无法打开 Simple Seismic Viewer，因为无法验证开发者”
请在“应用程序”文件夹中右键点击 **Simple Seismic Viewer.app** → **打开** → **打开**，或在终端中运行一次 `xattr -cr "/Applications/Simple Seismic Viewer.app"`。请参阅 [安装指南](../get-started/install.md)。

### 查看器占用了过多的内存或磁盘空间
请打开 **工具 → 缓存与存储...**（或点击右下角状态栏的缓存读数），调低 **内存缓存（RAM Cache）** 或 **磁盘缓存（Disk Cache）** 上限，或点击 **清空内存缓存 / 清空磁盘缓存**。
