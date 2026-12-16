# 获取帮助与报告缺陷

发现了程序错误、无法按预期打开的 SEG-Y 文件，或有希望新增的功能？欢迎在 [问题追踪器（Issue Tracker）](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues) 提交工单。

## 缺陷报告应包含的信息

您提供的上下文越完整，我们复现和修复问题的速度就越快：

1. **操作系统与版本**（例如 macOS 15 Apple Silicon、Windows 11、Ubuntu 24.04）。
2. **数据集格式与大致大小**（SEG-Y / Zarr / MDIO，例如 `12 GB SEG-Y, 3D`）。
3. **数据存储位置**（本地 SSD、Lustre/NFS、SSH/SFTP、S3、Yandex Cloud、GCS 或 HTTPS）。
4. **道头详情（针对 SEG-Y 问题）：** **道头 / 结构** 视图的截图（展示二进制文件头、**观测系统与字节序** 以及前几行道头表格）—— 无需分享任何专有地震振幅数据。
5. **精确的复现步骤** 以及底部状态栏显示的提示信息。

## 安全漏洞报告

如果您发现了安全漏洞（例如涉及凭据存储或 SSH 命令解析的问题），请遵循 [SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md) 中的流程进行报告。
