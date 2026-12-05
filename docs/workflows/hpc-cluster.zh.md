# 无需拷贝，直接查看 HPC 集群上的数据

Simple Seismic Viewer 通过 **SSH / SFTP** 直接连接您的 HPC 集群，仅按需流式读取您当前查看的切片。无需在集群上安装任何服务端软件，无需将数 TB 数据拷贝到笔记本，也无需忍受卡顿的 X11 / VNC 会话。

![远程连接中心](../assets/remote-palette.png)

## 1. 确认终端中 SSH 可正常使用

Simple Seismic Viewer 直接复用系统标准的 `ssh` 配置（`~/.ssh/config`、SSH 密钥、跳板机、Kerberos 及双因素认证）。**只要 `ssh mycluster` 在您的终端中可用，就能在 Simple Seismic Viewer 中直接使用。**

如果集群位于跳板机（Bastion / Jump Host）之后，请在 `~/.ssh/config` 中添加类似配置：

```sshconfig
Host bastion
    HostName bastion.company.com
    User yourname
    IdentityFile ~/.ssh/id_ed25519

Host mycluster
    HostName login01.internal.cluster
    User yourname
    ProxyJump bastion
    ControlMaster auto
    ControlPath ~/.ssh/cm-%r@%h:%p
    ControlPersist 10m
```

!!! tip "为什么 `ControlMaster` 对双因素认证（2FA）很有帮助"
    配置 `ControlMaster auto` 和 `ControlPersist 10m` 后，您只需在终端中认证一次（包括硬件令牌或 Duo/OTP 2FA），Simple Seismic Viewer 就会直接复用该活跃 SSH 连接，无需再次提示 2FA。

## 2. 从 Simple Seismic Viewer 连接

1. 打开 **远程连接**：
   - **macOS：** ++cmd+shift+o++ 或 **文件 → 连接远程存储...**
   - **Windows / Linux：** ++ctrl+shift+o++ 或 **文件 → 连接远程存储...**
   - 或点击左下角状态栏中的 **Remote** 按钮。
2. 选择 **SSH / HPC**，然后：
   - 直接选择从 `~/.ssh/config` 自动发现的任意主机，**或者**
   - 粘贴 SSH 命令（例如 `ssh user@cluster:/lustre/surveys/fwi_run -J bastion`）并点击 **解析**。
3. 点击 **浏览文件夹...** 导航至集群目录（例如 `/lustre/projects/north_sea/`），然后对包含 SEG-Y、Zarr 或 MDIO 数据的文件夹点击 **打开**。
4. 可选点击 **保存配置**，下次只需两步即可重新连接（可用 ++up++ / ++down++ 切换已保存配置并按 ++enter++ 连接）。

## 3. 网络实际传输的数据量

- 打开一个 100 GB 的规则 SEG-Y 数据体仅传输 **几 KB** 数据（文件头加上约 28 次小型道头探测以确定网格几何）。
- 切换至一条新的 **主测线（Inline）** 仅传输该单个 2D 切片（通常为 **0.5–4 MB**）。
- 已浏览过的切片会保留在本地内存与磁盘缓存中，回看时瞬时显示且不产生任何网络流量。
- 快速平移或拖动切片时，被跳过的切片的在途请求会自动取消，保证界面始终流畅响应。

## 故障排查

- **SSH 反复要求输入密码或 2FA 验证码：** 请先在终端中建立复用会话（在 `~/.ssh/config` 中启用 `ControlMaster auto` 并运行 `ssh -MNf mycluster`），或将私钥添加到 `ssh-agent`（`ssh-add ~/.ssh/id_ed25519`）。
- **提示“Permission denied”或文件夹为空：** 请确认远程路径存在且您具备读取权限（通过 `ssh mycluster` 运行 `ls -la /lustre/your/path`）。
- **大型不规则 SEG-Y 以 2D 回退模式打开：** 通过 SSH 打开时，查看器会刻意避免扫描数百万个道头。如需一次性构建 3D 索引（并缓存到本地），请点击 **工具 → 缓存与存储... → 构建 .idx**。
- **通过 SSH 查看时间切片比主测线慢：** 在标准按主测线排列的 SEG-Y 文件中，读取主测线是一次连续读取，而时间切片需要从每条地震道读取单个采样点。若需通过网络快速交互查看时间切片，分块存储格式 **Zarr** 或 **MDIO** 会快得多。
