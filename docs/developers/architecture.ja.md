# アーキテクチャ: 大容量データを高速に保つ仕組み

Simple Seismic Viewer は Rust (`edition = 2021`) で記述されており、イミディエイトモード描画に `eframe` / `egui`、ノンブロッキングなバックグラウンド I/O に `tokio` を使用しています。50 MB のローカルキューブであれ、Lustre や S3 上の 200 GB サーベイであれ、すべてのデータセットが同一のアウトオブコアパイプラインを通過します。

## データフロー

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + byte mapping + O(1) probe / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Async Scheduling & Two-Tier Cache"]
        Q["SliceScheduler\n(per-slot CancelToken)"]
        R["RAM LRU Cache\n(decoded Slice2D)"]
        D["Disk LRU Cache\n(.idx indices + remote chunks)"]
    end

    subgraph UI["egui Immediate-Mode UI"]
        V2["2D Viewport + 1D Trace / FFT"]
        V3["3D Cube & Cutaway"]
        HD["Headers / Structure + Live Preview"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## コア設計の選択

### 1. 統一された `ByteStore` と範囲結合読み取り
すべての SEG-Y I/O は `ByteStore` トレイト (`src/storage.rs`) を経由します:
- **`LocalMmapStore`**: ローカル SSD 向けのゼロコピー・メモリマップアクセス。
- **`LocalPreadStore`**: 自動範囲結合（`read_ranges_coalesced` により最大 64 KB の近接ギャップを 4 MB 以下のスパンへ統合）を備えた位置指定 `pread`。`mmap` のページフォルト多発がスループットを低下させる Lustre / NFS 環境向け。
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Apache `object_store` 上に構築され、S3/Yandex/MinIO、GCS、HTTP(S) およびリアルタイム `NetworkTelemetry` に対応。
- **`SftpByteStore`** (`src/sftp.rs`): `openssh-sftp-client` 経由でユーザーのシステム `ssh -s sftp` バイナリを呼び出し、SSH を再実装することなく `~/.ssh/config`、`ProxyJump`、`ControlMaster`、Kerberos、2FA をそのまま継承。

### 2. アウトオブコア SEG-Y エンジン (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **エンディアンと rev2 の判定:** まずバイナリオフセット 96..100 の SEG-Y rev2 定数（`0x01020304`/`0x04030201`）を確認し、続いてバイナリヘッダフィールド、ファイルサイズの割り切れ性（バイト 3505–3506 の拡張テキストファイルヘッダを考慮）、および先頭トレースの整合性をスコア化します。
- **O(1) 規則格子プローブ:** 最初のインライン/クロスライン遷移を二分探索で見つけ、キューブ全体に分散した約 28 箇所のプローブ点を検証してから `RegularInlineMajor` または `RegularXlineMajor` と確定します。
- **ヘッダバイト自動検出:** 標準の `189 / 193` で 3D 格子が得られない場合、`detect_geometry_bytes` が連続＋ストライド抽出したコンパクトなトレースヘッダ群をスキャンし、`int32`/`int16` サブスライスの重複を排除しつつ UTM 座標オフセットにペナルティを課して `(inline, crossline)` 候補ペアをスコア評価します。
- **コンパクト `.idx` キャッシュ (`VPIDX001`):** 不規則サーベイは `(inline, crossline) -> trace_idx` ルックアップテーブルを `(uri, file_len, mtime, endian + mapping tag)` をキーとしてディスクにキャッシュするため、カスタムバイトマッピングが標準インデックスと衝突することはありません。

### 3. クラウドネイティブな Zarr と MDIO (`src/zarr_ooc.rs`)
- `zarrs` + `zarrs_object_store` 上に構築され、Blosc、Zstd、Gzip、ZFP コーデックに対応。
- `statsV1` 優先のメタデータオープンにより、オープン時のチャンクスキャンを回避。
- インライン、クロスライン、タイムスライスの各軸でチャンクストライドによる段階的プレビューを備えた 48 並列チャンクストリーミングを実現。

### 4. ノンブロッキング `SliceScheduler` と 2 階層 LRU キャッシュ (`src/cache.rs`)
- 各ビューポートスロット `(win_id, vol_id, plane_tag)` ごとに `CancelToken` を管理。新しいスライスへスクラブすると古い進行中リクエストが即座にキャンセルされるため、高遅延リンク越しでも UI は 60 FPS を維持します。
- デコード済み `Slice2D` バッファはバイト上限付き RAM LRU キャッシュに常駐し、リモートチャンクと `.idx` インデックスは上限付きディスク LRU キャッシュに永続化されます。

### 5. セキュリティと OS 統合
- 秘密情報は `keyring`（macOS キーチェーン、Windows 資格情報マネージャー、Linux Secret Service）経由で保存。
- ネイティブ macOS メニューバー (`muda`) および `objc2-app-kit` 経由の `NSWindow.allowsAutomaticWindowTabbing = false`。
