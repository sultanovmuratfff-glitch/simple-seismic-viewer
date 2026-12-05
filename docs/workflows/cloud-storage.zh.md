# 从云端对象存储打开数据

Simple Seismic Viewer 可直接从 **Amazon S3**、**Yandex Object Storage**、**MinIO / S3 兼容服务器**、**Google Cloud Storage** 及 **HTTPS** 存储桶流式读取 SEG-Y、Zarr 和 MDIO 工区数据，无需将完整数据集下载到笔记本电脑。

通过 **文件 → 连接远程存储...**（macOS 按 ++cmd+shift+o++，Windows/Linux 按 ++ctrl+shift+o++）或点击左下角状态栏的 **Remote** 按钮打开 **远程连接**。

![远程连接中心](../assets/remote-palette.png)

## 按云服务商连接

=== "Amazon S3"

    1. 选择 **S3 / S3 兼容存储**。
    2. 输入存储桶路径，例如 `s3://my-seismic-bucket/north_sea/`。
    3. 设置 **区域**（例如 `eu-west-1` 或 `us-east-1`）。标准 AWS S3 请将 **终端节点 URL** 留空。
    4. 凭据配置：
       - 将 **Access Key ID** 和 **Secret Key** 留空，以自动使用现有的 `~/.aws/credentials` 或环境变量（`AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`），**或者**
       - 直接输入密钥 —— 密钥会安全保存在 **操作系统钥匙串**（macOS Keychain、Windows 凭据管理器、Linux Secret Service）中，绝不以明文存储。
    5. 点击 **浏览文件夹...** 查看存储桶前缀，或直接点击 **连接**。

    !!! tip "AWS S3 最小只读 IAM 策略"
        Simple Seismic Viewer 仅读取数据，绝不修改存储桶中的任何对象。建议仅授予最小只读权限：
        ```json
        {
          "Version": "2012-10-17",
          "Statement": [
            {
              "Effect": "Allow",
              "Action": ["s3:ListBucket"],
              "Resource": "arn:aws:s3:::my-seismic-bucket",
              "Condition": { "StringLike": { "s3:prefix": ["north_sea/*"] } }
            },
            {
              "Effect": "Allow",
              "Action": ["s3:GetObject"],
              "Resource": "arn:aws:s3:::my-seismic-bucket/north_sea/*"
            }
          ]
        }
        ```

=== "Yandex Cloud"

    1. 选择 **S3 / S3 兼容存储**。
    2. 输入存储桶 URI：`s3://my-bucket/surveys/`。
    3. 将 **终端节点 URL** 设为 `https://storage.yandexcloud.net`，**区域** 设为 `ru-central1`。
    4. 在 Yandex Cloud 控制台为具有 `storage.viewer`（只读）角色的服务账号创建静态访问密钥，并输入 **Access Key ID** 和 **Secret Key**（保存在操作系统钥匙串中）。
    5. 点击 **浏览文件夹...** 或 **连接**。

=== "MinIO / 自建 S3"

    1. 选择 **S3 / S3 兼容存储**。
    2. 输入 `s3://my-bucket/prefix/` 以及服务器的 **终端节点 URL**（例如 `http://10.0.0.15:9000` 或 `https://s3.internal.company.com`）。
    3. 对于 IP 或 localhost 地址会自动使用路径风格 URL；仅当服务器使用子域名存储桶时才开启 **虚拟主机风格 S3**。
    4. 输入 Access Key 和 Secret Key，然后点击 **连接**。

=== "Google Cloud Storage (GCS)"

    1. 选择 **Google Cloud Storage (GCS)**。
    2. 输入存储桶 URI：`gs://my-seismic-bucket/surveys/`。
    3. 身份认证：
       - 将服务账号字段留空，以使用通过 `gcloud auth application-default login` 配置的 **应用默认凭据（ADC）**，**或者**
       - 指定只读服务账号的 JSON 密钥文件（`roles/storage.objectViewer`）。
    4. 点击 **浏览文件夹...** 或 **连接**。

=== "HTTPS（公开 / 预签名）"

    1. 选择 **HTTP(S)**。
    2. 输入目录或 Zarr/MDIO 存储的基础 URL（例如 `https://data.example.org/seismic/f3.zarr/`）。
    3. 点击 **连接**。

## 已保存配置与工作区持久化

- 点击 **保存配置** 可将连接保存在 **远程连接** 中，之后可使用 ++up++ / ++down++ 和 ++enter++ 快速重连。
- 与本地文件夹一样，每个远程文件夹都会独立保存 **15 个工作区**。

## 故障排查

- **`403 Forbidden` 或 `AccessDenied`：** 请确认 IAM 策略同时包含 `ListBucket`（用于列举文件夹中的文件）和 `GetObject`（用于读取切片）。
- **S3 / Yandex Cloud 报错 `SignatureDoesNotMatch`：** 请仔细核对 **区域** 是否与存储桶一致（Yandex Cloud 为 `ru-central1`），并检查 Secret Key 中是否有多余空格。
- **云端 SEG-Y 时间切片较慢：** SEG-Y 按地震道顺序存储，读取时间切片需要跨大量地震道发起小范围字节读取。如需在云端流畅交互浏览全部三个方向（主测线、联络线、时间切片），**Zarr** 或 **MDIO** 格式会快得多。
