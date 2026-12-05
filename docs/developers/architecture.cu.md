# Архитектура: како велике дане остајут быстрыми

Simple Seismic Viewer написаны јест на Rust (`edition = 2021`) с користањем `eframe` / `egui` за рендеринг у режиму непосреднога вида (immediate-mode) и `tokio` за неблокирујучи фоновы I/O. Кажды набор даных — будь то локалны куб 50 MB или сјемка 200 GB на Lustre или S3 — проходит через једин и тот же конвејер без загрузки у RAM (out-of-core).

## Поток даных

```mermaid
flowchart LR
    subgraph Storage["ByteStore / ObjectStore"]
        L["LocalMmapStore / LocalPreadStore"]
        S["SftpByteStore (OpenSSH)"]
        C["ObjectStoreByteStore (S3 / GCS / HTTP)"]
    end

    subgraph Sources["VolumeSource"]
        SG["SegyOutOfCoreSource\n(endian + мапинг бајтов + O(1) проба / .idx)"]
        ZR["ZarrMdioSource\n(Zarr v2/v3, MDIO v0/v1, ZFP/Blosc/Zstd)"]
        DV["LazyDerivedSource\n(Raw A-B, Abs, L1, L2, RMS)"]
    end

    subgraph Sched["Асинхронны планировшчик и двууровневы кеш"]
        Q["SliceScheduler\n(CancelToken за слот)"]
        R["RAM LRU-кеш\n(декодированы Slice2D)"]
        D["Дисковы LRU-кеш\n(индексы .idx + удаљене фрагменты)"]
    end

    subgraph UI["Интерфејс egui (Immediate-Mode)"]
        V2["2D окно + 1D траса / FFT"]
        V3["3D куб и высєчка"]
        HD["Заглавја / Структура + Предпросмотр уживо"]
    end

    Storage --> Sources
    Sources --> Q
    Q <--> R
    Sources <--> D
    Q --> UI
```

## Кључеве архитектурне рєшења

### 1. Једины `ByteStore` и обједињење чтења дијапазонов
Весь I/O за SEG-Y проходит через трејт `ByteStore` (`src/storage.rs`):
- **`LocalMmapStore`**: Нуљ-копијны доступ через отображење у памєть (`mmap`) за локалных SSD.
- **`LocalPreadStore`**: Позицијны `pread` с автоматичным обједињењем дијапазонов (`read_ranges_coalesced`, склєивајучим сосєдне промежуткы до 64 KB у блоки ≤ 4 MB) за Lustre/NFS, гдє бури отказов страниц `mmap` снижајут пропускну способность.
- **`ObjectStoreByteStore`** (`src/cloud.rs`): Построены на Apache `object_store` с поддржкој S3/Yandex/MinIO, GCS и HTTP(S) плюс живој телеметријој `NetworkTelemetry`.
- **`SftpByteStore`** (`src/sftp.rs`): Вызываје системны бинарник користника `ssh -s sftp` через `openssh-sftp-client`, наслєдујучи `~/.ssh/config`, `ProxyJump`, `ControlMaster`, Kerberos и 2FA без повторној реализације протокола SSH.

### 2. Движок SEG-Y без загрузки у памєть (`src/segy_ooc.rs`, `src/segy_detect.rs`)
- **Опредељење порядка бајтов и rev2:** Провєрјаје константу SEG-Y rev2 (`0x01020304`/`0x04030201` по бинарному смєшчењу 96..100), затым оцєњиваје поља бинарнога заглавја, дєлимость размєра фајла (с учетом разширеных текстовых заглавјев на бајтах 3505–3506) и согласованость первој трасы.
- **Пробировање регуљарној сєткы за O(1):** Бинарным поиском находить первы переход инлајна/крослајна и провєрјаје ~28 разпрєдєљеных контрољных точек по кубу пред објављењем `RegularInlineMajor` или `RegularXlineMajor`.
- **Автоматичны поиск бајтов заглавја:** Коли стандартне `189 / 193` не дајут 3D сєтку, `detect_geometry_bytes` сканирује компактну смєсь послєдовательных и разреженых заглавјев трас ради оцєнкы кандидатных пар `(inline, crossline)`, исключајучи дубликаты подсрєзов `int32`/`int16` и штрафујучи смєшчења координат UTM.
- **Компактны кеш `.idx` (`VPIDX001`):** Нерегуљарне сјемкы кеширујут таблицу соответствија `(inline, crossline) -> trace_idx` на диску с кључом `(uri, file_len, mtime, endian + mapping tag)`, да бы пользовательске мапингы бајтов николи не конфликтовали со стандартными индексами.

### 3. Облачно-нативне Zarr и MDIO (`src/zarr_ooc.rs`)
- Построено на `zarrs` + `zarrs_object_store` с кодеками Blosc, Zstd, Gzip и ZFP.
- Отварање метаданых с приоритетом `statsV1` избєгаје сканировања фрагментов при отварању.
- 48-поточно паралелно потоково чтење фрагментов с прогресивным предпросмотром по осјам Инлајн, Крослајн и Врєменны срєз.

### 4. Неблокирујучи `SliceScheduler` и двууровневы LRU-кеш (`src/cache.rs`)
- Кажды слот окна просмотра `(win_id, vol_id, plane_tag)` отслеживаје `CancelToken`. Перелистывање на новы срєз мгновенно отмєњаје устарєле текуче запросы, да бы интерфејс сохрањал 60 FPS даже на каналах с высокој задержкој.
- Декодироване буферы `Slice2D` хранєт се у RAM LRU-кешу с контрољом бюджета бајтов; удаљене фрагменты и индексы `.idx` схрањајут се у ограниченом дисковом LRU-кешу.

### 5. Безопасность и интеграција с ОС
- Секреты схрањајут се через `keyring` (macOS Keychain, Windows Credential Manager, Linux Secret Service).
- Родна строка мењу macOS (`muda`) и `NSWindow.allowsAutomaticWindowTabbing = false` через `objc2-app-kit`.
