<p align="center">
  <img src="assets/logo-badge.png" alt="Логотип Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <strong>Меджусловјанскы</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Отварајте, изслєдујте и сравнивајте <strong>2D, 3D и 4D сєјсмичне сјемкы</strong> за секунды — на својем ноутбуку, HPC-кластеру или у облачном хранилишчу.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Релизы" /></a>
  <a href="docs/index.cu.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="Документација" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Платформы" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Лицензија MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="3D сєјсмичны преглєд у Simple Seismic Viewer" width="920" />
</p>

## Зашто Simple Seismic Viewer

Провєрка сєјсмичнога куба не должна означати:

- **Копировање терабајтов с кластера** лихо ради преглєда нєколикых инлајнов или провєркы геометрије заглавјев.
- **Борбу с тормозными сесијами VNC / X11** через VPN, да бы поглєдати на тест миграције.
- **Запуск тєжкога пакета интерпретације** (или писање једноразовога Python-скрипта) лихо ради сравнења двох запусков обработкы.

Simple Seismic Viewer — то једина легка настољна програма, ктора отвараје сјемкы објемом 100 ГБ и болєје мгновенно — читајучи лихо тыје срєзы, на кторе вы смотрите, и не измєњајучи исходне фајлы.

## Главне можности

- **Мгновенно отварање огромных сјемкок:** Преглєдајте папкы **SEG-Y**, **Zarr** и **MDIO** одразу. Автоматично опредељење порядка бајтов Big/Little-endian и авто-поиск бајтов геометрије једным кликом чисто обрабатывајут нестандартне поставкы SEG-Y.
- **Прєма робота с HPC-кластерами и облачными хранилишчами:** Подкључајте се через **SSH** (користајучи ваш обычны `~/.ssh/config`, бастион-хосты и 2FA) или отварајте бакеты **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage** и **HTTPS** со схранењем кључев у системној сврзкє кључев ОС.

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Центр удаљеных подкључењ" width="880" />
</p>

- **Сравнење двох запусков обработкы:** Свєзывајте паралелне окна просмотра, смєшивајте слоје перетєгивајемој **Завєсој (Swipe Curtain)**, режимом **Вигл поверх барвы**, **Алфа-прозрачностьју** или **Шаховницој**, или вычисљајте на лету објемы **Разницы (`A − B`)** и **Нормы**.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Сравнење двох запусков обработкы" width="880" />
</p>

- **Набљудење за 4D еволуцијој и задачами на кластеру уживо:** Превратите послєдовательность 3D-кубов (обновљења скорости FWI, итерације RTM или 4D-сјемкы) у плавну **4D Анимацију** со замроженој шкалој барв и набљудењем папкы **Уживо (Live)**.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="60-итерацијна 4D сєјсмична анимација у 3D-высєчкє" width="880" />
</p>

- **Быстры QC трас и инспекција заглавјев:** Кликните љубу трасу, да бы видєти јеј **1D форму сигнала**, **FFT-спектр**, **AGC** и **полосны фильтр Ормсби**; измєрјајте разстојања и врєме пробега **Линејкој**; преглєдајте заглавја EBCDIC/бинарне/трасы и настраивајте **Геометрију и порядок бајтов** с предпросмотром уживо.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Инспектор заглавјев и геометрије" width="880" />
</p>

- **15 схрањајемых рабочих пространств на папку:** Организујте произволне сєткы `N × M`, автоматически схрањајеме за кажду локалну или удаљену папку пројекта.

## Попробујте за 5 минут

1. **Скачајте** пакет за **macOS** (`.dmg`), **Windows** (`.zip`) или **Linux** (`.tar.gz`) со страницы [Релизы](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — см. [Установка](docs/get-started/install.cu.md).
2. **Отворите папку пројекта:** Натисните `Cmd+O` / `Ctrl+O` за локалну папку, `Cmd+Shift+O` / `Ctrl+Shift+O` за SSH-кластер или облачны бакет, или превлєките папку у окно.
3. **Превлєките сјемку у окно просмотра** и перелистывајте инлајны, крослајны, врєменне срєзы или перекључите се у **3D**.

Слєдујте пошаговому руководству [Ваша перва сјемка за 5 минут](docs/get-started/first-survey.cu.md).

## Поддрживане форматы и хранилишча

- **Сєјсмичне форматы:** SEG-Y (Big и Little-endian, произвољне бајты заглавјев), Zarr и MDIO — [подробности](docs/reference/formats-segy.cu.md)
- **Локалне и сетеве дискы:** дискы ноутбука, внєшне SSD, Lustre / NFS
- **Удаљене кластеры:** прємы SSH / SFTP — [руководство](docs/workflows/hpc-cluster.cu.md)
- **Облачне хранилишча:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [руководство](docs/workflows/cloud-storage.cu.md)

## Документација

- [Начало роботы](docs/get-started/install.cu.md) — Установка, 5-минутно уведење и обзор интерфејса
- [Рабоче сценарије](docs/workflows/segy-geometry.cu.md) — Исправљење бајтов SEG-Y, HPC SSH, Облако, Сравнење запусков, 4D уживо, QC трас
- [Справочник](docs/reference/formats-segy.cu.md) — Форматы, бајты SEG-Y, Настројкы, Горяче клавишы и трекпад, Глосариј
- [Помоч](docs/help/troubleshooting.cu.md) — Рєшење проблем и FAQ, Приватность и безопасность даных

Локалны предпросмотр цєлој документације на порту `4400`:

```bash
make docs-serve
# или: ./scripts/serve-docs.sh
```

## За разработчиков

Написано на Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). См. [Архитектура](docs/developers/architecture.cu.md), [Сборка из исходников](docs/developers/build-from-source.cu.md) и [Участије у пројекту](CONTRIBUTING.md).

## Источникы даных и Лицензија

- Отворене сєјсмичне наборы даных, упоминајеме у руководствах и примерах: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) и **Volve** (Equinor и бывше партнеры лицензије Volve, Equinor Open Data Licence).
- Simple Seismic Viewer разпрострањаје се под [лицензијој MIT](LICENSE).
