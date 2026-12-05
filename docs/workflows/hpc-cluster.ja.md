# コピー不要で HPC クラスタ上のデータを表示する

Simple Seismic Viewer は **SSH / SFTP** 経由で HPC クラスタに直接接続し、現在見ているスライスだけをストリーミングします。クラスタ側へのソフトウェアインストールも、ノート PC へのテラバイト級コピーも、遅延の大きい X11 / VNC セッションも必要ありません。

![リモート接続ハブ](../assets/remote-palette.png)

## 1. ターミナルで SSH が動作することを確認する

Simple Seismic Viewer はシステムの通常の `ssh` 設定（`~/.ssh/config`、SSH 鍵、踏み台/ジャンプホスト、Kerberos、2FA）をそのまま利用します。**ターミナルで `ssh mycluster` が動作するなら、Simple Seismic Viewer でもそのまま動作します。**

クラスタが踏み台/ジャンプホストの背後にある場合は、`~/.ssh/config` に次のようなブロックを追加します:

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

!!! tip "`ControlMaster` が 2FA に役立つ理由"
    `ControlMaster auto` と `ControlPersist 10m` を設定しておくと、ターミナルで一度認証（ハードウェアトークンや Duo/OTP の 2FA を含む）を済ませるだけで、Simple Seismic Viewer がそのアクティブな SSH 接続を再利用し、再度 2FA を求められることがなくなります。

## 2. Simple Seismic Viewer から接続する

1. **リモート接続** を開きます:
   - **macOS:** ++cmd+shift+o++ または **ファイル → リモートに接続...**
   - **Windows / Linux:** ++ctrl+shift+o++ または **ファイル → リモートに接続...**
   - または下部ステータスバー左下の **リモート** ピルをクリックします。
2. **SSH / HPC** を選び、次のいずれかを行います:
   - `~/.ssh/config` から自動検出されたホストを選択する、**または**
   - `ssh user@cluster:/lustre/surveys/fwi_run -J bastion` のような SSH コマンドを貼り付けて **解析** をクリックする。
3. **フォルダを参照...** をクリックしてクラスタ上のディレクトリ（例: `/lustre/projects/north_sea/`）を移動し、SEG-Y・Zarr・MDIO データが入ったフォルダで **開く** をクリックします。
4. 必要に応じて **プロファイルを保存** をクリックしておくと、次回から 2 クリックで再接続できます（保存済みプロファイルは ++up++ / ++down++ で選択し ++enter++ で接続できます）。

## 3. ネットワーク上を流れるデータ量

- 100 GB の規則格子 SEG-Y キューブを開く際の転送量は **数キロバイト** のみです（ファイルヘッダと、格子ジオメトリ判定用の約 28 回の小さなヘッダプローブ）。
- 新しい **インライン** へ移動すると、その 2D スライス 1 枚分（通常 **0.5〜4 MB**）だけが転送されます。
- 一度表示したスライスはローカルのメモリおよびディスクキャッシュに保持されるため、前のスライスへ戻る操作は瞬時に完了し、ネットワーク通信は発生しません。
- スライスを素早くパン移動・スクラブ操作している間は、スキップされたスライスの進行中リクエストが自動的にキャンセルされ、操作の応答性を保ちます。

## うまくいかない場合

- **SSH が毎回パスワードや 2FA を要求する:** まずターミナルで多重化セッションを開始するか（`~/.ssh/config` に `ControlMaster auto` を設定して `ssh -MNf mycluster`）、`ssh-agent` に鍵を登録してください（`ssh-add ~/.ssh/id_ed25519`）。
- **「Permission denied」またはフォルダが空になる:** リモートパスが存在し読み取り権限があるか確認してください（`ssh mycluster` 上で `ls -la /lustre/your/path`）。
- **大規模な不規則 SEG-Y が 2D フォールバックで開く:** SSH 経由では、オープン時に数百万件のトレースヘッダを全スキャンしないよう意図的に回避しています。3D インデックスを一度構築したい場合は **ツール → キャッシュとストレージ... → .idx を構築** をクリックしてください（ローカルにキャッシュされます）。
- **SSH 経由でタイムスライスがインラインより遅い:** 標準的なインライン優先の SEG-Y ファイルでは、インラインは 1 回の連続読み取りですが、タイムスライスは全トレースから 1 サンプルずつ読み取る必要があります。ネットワーク経由で高速にタイムスライスを見るには、チャンク格納された **Zarr** または **MDIO** がはるかに高速です。
