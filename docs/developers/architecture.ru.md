# Архитектура: как большие данные остаются быстрыми

Simple Seismic Viewer написан на Rust (`edition = 2021`) с использованием `eframe` / `egui` для рендеринга в режиме немедленного интерфейса (immediate-mode) и `tokio` для неблокирующего фонового ввода-вывода. Каждый набор данных — будь то локальный куб на 50 МБ или съёмка на 200 ГБ на Lustre или S3 — проходит через один и тот же out-of-core конвейер.

## Поток данных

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

## Ключевые архитектурные решения

### 1. Унифицированный `ByteStore` и объединение диапазонов чтения
Весь ввод-вывод SEG-Y проходит через типаж `ByteStore` (`src/storage.rs`):
- **`LocalMmapStore`**: доступ с нулевым копированием через отображение в память для локальных SSD.
- **`LocalPreadStore`**: позиционный `pread` с автоматическим объединением диапазонов (`read_ranges_coalesced`, объединяющим соседние промежутки до 64 КБ в чтения ≤ 4 МБ) для Lustre/NFS, где штормы страничных отказов `mmap` снижают пропускную способность.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): построен на Apache `object_store` с поддержкой S3/Yandex/MinIO, GCS и HTTP(S), а также телеметрии в реальном времени `NetworkTelemetry`.
- **`SftpByteStore`** (`src/sftp.rs`): запускает системный бинарник `ssh -s sftp` через `openssh-sftp-client`, автоматически наследуя `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos и 2FA без повторной реализации протокола SSH.

### 2. Out-of-core движок SEG-Y (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Определение порядка байтов и Rev 2:** проверяет константу SEG-Y rev2 (`0x01020304`/`0x04030201` по смещению бинарного заголовка 96..100), затем оценивает поля бинарного заголовка, кратность размера файла (с учётом расширенных текстовых заголовков в байтах 3505–3506) и согласованность первой трассы.
- **Зондирование регулярной сетки за O(1):** бинарным поиском находит первый переход инлайна/кросслайна и проверяет ~28 распределённых контрольных точек по кубу, прежде чем классифицировать куб как `RegularInlineMajor` или `RegularXlineMajor`.
- **Автоматический поиск байтов заголовков:** если стандартные `189 / 193` не дают 3D-сетку, `detect_geometry_bytes` сканирует компактную выборку последовательных и прореженных заголовков трасс, оценивая пары-кандидаты `(inline, crossline)` с дедупликацией псевдонимов `int32`/`int16` и штрафованием координатных смещений UTM.
- **Компактный кэш `.idx` (`VPIDX001`):** нерегулярные съёмки кэшируют таблицу соответствия `(inline, crossline) -> trace_idx` на диске с ключом `(uri, file_len, mtime, endian + mapping tag)`, чтобы пользовательские раскладки байтов никогда не конфликтовали со стандартными индексами.

### 3. Облачные Zarr и MDIO (`src/zarr_ooc.rs`)
- Построены на `zarrs` + `zarrs_object_store` с кодеками Blosc, Zstd, Gzip и ZFP.
- Первоочередное чтение метаданных `statsV1` позволяет не сканировать блоки при открытии.
- 48-поточная параллельная подгрузка блоков с прогрессивным предпросмотром по осям Инлайн, Кросслайн и Z-срез.

### 4. Неблокирующий `SliceScheduler` и двухуровневый LRU-кэш (`src/cache.rs`)
- Каждый слот окна просмотра `(win_id, vol_id, plane_tag)` отслеживает свой `CancelToken`. Быстрая перемотка к новому срезу немедленно отменяет устаревшие запросы, сохраняя 60 FPS даже на каналах с высокой задержкой.
- Декодированные буферы `Slice2D` хранятся в RAM LRU-кэше с ограничением по байтам; удалённые блоки и индексы `.idx` сохраняются в ограниченном дисковом LRU-кэше.

### 5. Безопасность и интеграция с ОС
- Секреты хранятся через `keyring` (macOS Keychain, Windows Credential Manager, Linux Secret Service).
- Нативное меню macOS (`muda`) и отключение автоматических вкладок окна (`NSWindow.allowsAutomaticWindowTabbing = false`) через `objc2-app-kit`.
