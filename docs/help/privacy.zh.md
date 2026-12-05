# 隐私与数据安全

地震数据通常属于专有和机密资产。Simple Seismic Viewer 的设计宗旨是确保您的数据始终安全且完全由您掌控。

## 对地震数据的严格只读访问

- **绝不修改您的原始文件。** Simple Seismic Viewer 以严格只读模式打开本地、SSH、S3、GCS 和 HTTP 数据集。
- 所有显示层面的调整 —— 包括色标、限幅、AGC、带通滤波、派生的差值/范数数据体，乃至 *道头 / 结构* 中的 **应用道头更改** —— 均仅在当前会话的内存中生效，绝不会回写到您的 `.sgy`、Zarr 或 MDIO 文件中。

## 零遥测、无云端中转

- Simple Seismic Viewer **无任何分析统计、无任何遥测数据采集、无任何后台回传通信**。
- 所有远程连接（SSH/SFTP、S3、Yandex Cloud、GCS、HTTPS）均从您的设备**直连**至您的计算集群或对象存储桶 —— 绝不经由任何第三方服务代理。

## 凭据存储方式

- **SSH：** 直接调用您的系统 `ssh` 客户端、`~/.ssh/config` 与 `ssh-agent`。Simple Seismic Viewer 绝不复制或保存您的 SSH 私钥。
- **S3 / Yandex Cloud / GCS：** 连接元数据（存储桶 URI、区域、终端节点、配置名称）保存在 `profiles.json` 中。**密钥与令牌绝不以明文形式写入文件**，而是直接安全存储在操作系统的原生凭据管理器中：
  - **macOS：** macOS 钥匙串（Keychain）
  - **Windows：** Windows 凭据管理器（Credential Manager）
  - **Linux：** Secret Service（GNOME Keyring / KWallet）

## 本地缓存中存储的内容

- **磁盘缓存** 用于保存几何索引（`.idx`）与最近读取的远程数据块，以便再次查看同一切片时能够瞬时加载。
- 如果您使用共享工作站，或需要清除机密工区的缓存数据块，请打开 **工具 → 缓存与存储...** 并点击 **清空磁盘缓存**（或直接删除 [设置](../reference/settings.md) 中列出的缓存目录）。
