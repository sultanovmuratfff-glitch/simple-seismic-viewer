---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
数秒内打开、探索并对比 <strong>2D、3D 与 4D 地震数据体</strong> —— 无论位于本地笔记本、HPC 集群还是云端对象存储。
</p>

<div class="ssv-hero-actions" markdown>
[下载与安装](get-started/install.md){ .md-button .md-button--primary }
[5 分钟上手您的第一个工区](get-started/first-survey.md){ .md-button }
</div>

![Simple Seismic Viewer 3D 地震数据体探索](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **海量数据，无需等待**

    ---

    瞬时打开 100 GB 以上的地震数据体。仅从磁盘或网络按需读取您当前正在查看的切片。

    [:octicons-arrow-right-24: 支持的数据格式](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **直连集群与云端，无需拷贝**

    ---

    直接在 HPC 集群或云端对象存储中浏览地震数据，无需将数 TB 文件下载到本地笔记本。

    [:octicons-arrow-right-24: 在 HPC 集群上查看数据](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **数秒内完成对比、动画与质控**

    ---

    通过卷帘对比两次处理结果，以 4D 方式观察 FWI/RTM 迭代演化，并随时检查任意地震道的波形与频谱。

    [:octicons-arrow-right-24: 对比两次处理结果](workflows/compare-runs.md)

</div>

## 适用人群

- **地震处理地球物理师：** 直接在集群上检查偏移成像、去噪测试与工区观测系统。
- **成像与 FWI 研究人员：** 以 4D 方式追踪速度模型更新与波场在各次迭代中的演化。
- **地震解释人员：** 在导入大型解释工作站之前，快速对交付的 SEG-Y 数据进行质控。
- **高校师生与科研人员：** 在 macOS、Windows 或 Linux 上探索公开的地震数据集。

## 支持的生态

- **地震数据格式：** SEG-Y、Zarr 与 MDIO —— 请参阅 [数据格式与 SEG-Y 道头字节](reference/formats-segy.md)
- **本地与共享存储：** 笔记本硬盘、外置 SSD 以及集群文件系统（Lustre、NFS）
- **远程计算集群：** 直连 SSH / SFTP 访问 —— 请参阅 [在 HPC 集群上查看数据](workflows/hpc-cluster.md)
- **云端对象存储：** Amazon S3、Yandex Cloud、Google Cloud Storage 与 HTTPS —— 请参阅 [从云端对象存储打开数据](workflows/cloud-storage.md)
