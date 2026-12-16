# ヘルプとバグ報告

バグ、想定通りに開けない SEG-Y ファイル、または追加してほしい機能を見つけましたか？ [Issue Tracker](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/issues) からイシューを作成してください。

## バグ報告に含める情報

詳しい情報をいただけるほど、問題の再現と修正が迅速に進みます:

1. **OS とバージョン**（例: macOS 15 Apple Silicon、Windows 11、Ubuntu 24.04）。
2. **データセットの形式とおおよそのサイズ**（SEG-Y / Zarr / MDIO、例: `12 GB SEG-Y, 3D`）。
3. **データの保管場所**（ローカル SSD、Lustre/NFS、SSH/SFTP、S3、Yandex Cloud、GCS、HTTPS）。
4. **ヘッダ詳細（SEG-Y 関連の問題の場合）:** **ヘッダ / 構造** ビューのスクリーンショット（バイナリヘッダ、**ジオメトリとバイト順**、およびトレースヘッダの先頭数行が写っているもの）。機密の地震振幅データ自体を共有する必要はありません。
5. **正確な再現手順** と下部ステータスバーに表示されたメッセージ。

## セキュリティ上の問題

セキュリティの脆弱性（認証情報の扱いや SSH コマンド解析に関連する問題など）を発見した場合は、[SECURITY.md](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/blob/main/SECURITY.md) の手順に従ってください。
