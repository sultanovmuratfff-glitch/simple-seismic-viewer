# 系统架构：海量数据如何保持高速响应

Simple Seismic Viewer 采用 Rust（`edition = 2021`）编写，使用 `eframe` / `egui` 进行即时模式（immediate-mode）渲染，并基于 `tokio` 实现非阻塞后台 I/O。无论数据集是本地 50 MB 的小数据体，还是位于 Lustre 或 S3 上的 200 GB 工区，都会流经同一套核外（out-of-core）处理管线。

## 数据流向

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(字节序 + 字节映射 + O(1) 探测 / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["异步调度与两级缓存"]
        Q["SliceScheduler\n(按槽位 CancelToken)"]
        R["内存 LRU 缓存\n(已解码 Slice2D)"]
        D["磁盘 LRU 缓存\n(.idx 索引 + 远程数据块)"]
    end

    subgraph UI["egui 即时模式界面"]
        V2["2D 视口 + 1D 地震道 / FFT"]
        V3["3D 立方体与剖切视图"]
        HD["道头 / 结构 + 实时预览"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## 核心设计决策

### 1. 统一的 `ByteStore` 与区间合并读取
所有 SEG-Y I/O 均通过 `ByteStore` trait（`src/storage.rs`）完成：
- **`LocalMmapStore`**：面向本地 SSD 的零拷贝内存映射访问。
- **`LocalPreadStore`**：支持自动区间合并（`read_ranges_coalesced`，将间隔不超过 64 KB 的相邻读取合并为 ≤ 4 MB 的连续跨度）的定位 `pread` 访问，专为 Lustre/NFS 设计，避免 `mmap` 缺页中断风暴导致吞吐下降。
- **`ObjectStoreByteStore`**（`src/cloud.rs`）：基于 Apache `object_store` 构建，支持 S3/Yandex/MinIO、GCS 与 HTTP(S)，并集成实时 `NetworkTelemetry`。
- **`SftpByteStore`**（`src/sftp.rs`）：通过 `openssh-sftp-client` 调用用户系统的 `ssh -s sftp` 二进制程序，无缝继承 `~/.ssh/config`、`ProxyJump`、`ControlMaster`、Kerberos 与双因素认证（2FA），无需重复实现 SSH 协议。

### 2. 核外 SEG-Y 引擎（`src/segy_ooc.rs`、`src/segy_detect.rs`）
- **字节序与 rev2 检测：** 首先检查二进制文件头偏移 `96..100` 处的 SEG-Y rev2 魔数（`0x01020304`/`0x04030201`），随后综合评估二进制头字段、文件大小整除性（包含字节 3505–3506 处的扩展文本文件头）以及首道一致性。
- **O(1) 规则网格探测：** 二分查找首个主测线/联络线跳变点，并在整个数据体内验证约 28 个均匀分布的探测点，确认无误后将其标记为 `RegularInlineMajor` 或 `RegularXlineMajor`。
- **道头字节位置自动发现：** 当标准字节 `189 / 193` 无法构成 3D 网格时，`detect_geometry_bytes` 会扫描一组紧凑的连续与跨步抽样道头，为候选 `(inline, crossline)` 字节对打分，同时去除 `int32`/`int16` 子切片别名重复并惩罚 UTM 坐标偏移。
- **紧凑型 `.idx` 缓存（`VPIDX001`）：** 不规则工区会将 `(inline, crossline) -> trace_idx` 查找表缓存至磁盘，索引键由 `(uri, file_len, mtime, endian + mapping tag)` 组成，确保自定义字节映射不会与标准索引发生冲突。

### 3. 云原生 Zarr 与 MDIO（`src/zarr_ooc.rs`）
- 基于 `zarrs` + `zarrs_object_store` 构建，支持 Blosc、Zstd、Gzip 与 ZFP 编解码器。
- 打开时优先读取 `statsV1` 元数据，避免扫描数据块。
- 支持 48 路并发数据块流式读取，并在主测线、联络线与时间切片三个方向上提供按块跨步的渐进式预览。

### 4. 非阻塞 `SliceScheduler` 与两级 LRU 缓存（`src/cache.rs`）
- 每个视口槽位 `(win_id, vol_id, plane_tag)` 均维护独立的 `CancelToken`。拖动切换到新切片时会立即取消过期的在途请求，确保即使在高延迟链路上界面也能保持 60 FPS。
- 已解码的 `Slice2D` 缓冲区存放在受字节预算控制的内存 LRU 缓存中；远程数据块与 `.idx` 索引则持久化于容量受限的磁盘 LRU 缓存中。

### 5. 安全性与操作系统集成
- 密钥凭据通过 `keyring` 存储在操作系统原生凭据库中（macOS Keychain、Windows Credential Manager、Linux Secret Service）。
- 通过 `muda` 提供原生 macOS 菜单栏，并通过 `objc2-app-kit` 设置 `NSWindow.allowsAutomaticWindowTabbing = false`。
