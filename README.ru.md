<p align="center">
  <img src="assets/logo-badge.png" alt="Логотип Simple Seismic Viewer" width="88" />
</p>

<h1 align="center">Simple Seismic Viewer</h1>

<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong> · <a href="README.isv.md">Меджусловјанскы</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.fr.md">Français</a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Открывайте, исследуйте и сравнивайте <strong>2D, 3D и 4D сейсмические съёмки</strong> за считанные секунды — на ноутбуке, HPC-кластере или в облачном хранилище.
</p>

<p align="center">
  <a href="https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases"><img src="https://img.shields.io/badge/download-Releases-0052a4.svg" alt="Релизы" /></a>
  <a href="docs/index.ru.md"><img src="https://img.shields.io/badge/docs-User%20Guide-0052a4.svg" alt="Документация" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="Платформы" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Лицензия MIT" /></a>
</p>

<p align="center">
  <img src="docs/assets/3d-cube.png" alt="3D-просмотр сейсмического куба в Simple Seismic Viewer" width="920" />
</p>

## Зачем нужен Simple Seismic Viewer

Проверка сейсмического куба не должна означать:

- **Копирование терабайтов с кластера** только ради того, чтобы просмотреть несколько инлайнов или проверить геометрию заголовков.
- **Борьбу с тормозящими сессиями VNC / X11** через VPN для оценки теста миграции.
- **Запуск тяжёлого интерпретационного комплекса** (или написание одноразового Python-скрипта), чтобы просто сравнить два прогона обработки.

Simple Seismic Viewer — это лёгкое настольное приложение, которое мгновенно открывает съёмки объёмом от 100 ГБ, считывая только просматриваемые срезы и не изменяя исходные файлы.

## Ключевые возможности

- **Мгновенное открытие массивных съёмок:** работайте напрямую с папками **SEG-Y**, **Zarr** и **MDIO**. Автоопределение порядка байтов Big/Little-endian и автопоиск байтов геометрии в один клик корректно обрабатывают нестандартные поставки SEG-Y.
- **Прямая работа с HPC-кластерами и облачным хранилищем:** подключайтесь по **SSH** (используя ваш обычный `~/.ssh/config`, бастион-хосты и 2FA) или открывайте бакеты **Amazon S3**, **Yandex Cloud**, **Google Cloud Storage** и **HTTPS** с хранением учётных данных в системном хранилище ключей (Keychain).

<p align="center">
  <img src="docs/assets/remote-palette.png" alt="Центр удалённых подключений" width="880" />
</p>

- **Сравнение двух прогонов обработки:** связывайте окна просмотра, накладывайте слои с помощью перетаскиваемой **шторки (Swipe Curtain)**, режима **Wiggle поверх цвета**, **прозрачности (Alpha)** или **шахматной сетки**, либо на лету вычисляйте кубы **разности (`A − B`)** и **потрассовой нормы**.

<p align="center">
  <img src="docs/assets/compare-runs.png" alt="Связанное сравнение двух прогонов рядом" width="880" />
</p>

- **Наблюдение за 4D-эволюцией и живыми расчётами на кластере:** объединяйте серию 3D-кубов (итерации FWI, шаги RTM или разновременные 4D-съёмки) в плавную **4D-анимацию** с закреплённой шкалой цветов и режимом **Live** для отслеживания новых файлов в папке.

<p align="center">
  <img src="docs/assets/4d-animation.gif" alt="4D-анимация 60 итераций в 3D-режиме с вырезом" width="880" />
</p>

- **Быстрый контроль качества (QC) и инспекция заголовков:** нажимайте на любую сейсмотрассу, чтобы увидеть **1D-форму волны**, **спектр БПФ**, **АРУ (AGC)** и **полосовой фильтр Ормсби**; измеряйте расстояния и времена пробега **линейкой**; просматривайте заголовки EBCDIC / бинарный / трасс и настраивайте **геометрию и порядок байтов** с предпросмотром в реальном времени.

<p align="center">
  <img src="docs/assets/headers-structure.png" alt="Инспектор заголовков и геометрии" width="880" />
</p>

- **15 сохраняемых рабочих областей на папку:** настраивайте произвольные сетки `N × M`, которые автоматически сохраняются для каждой локальной или удалённой папки проекта.

## Попробуйте за 5 минут

1. **Скачайте** пакет для **macOS** (`.dmg`), **Windows** (`.zip`) или **Linux** (`.tar.gz`) со страницы [Релизов](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases) — см. [Установка](docs/get-started/install.ru.md).
2. **Откройте папку проекта:** нажмите `Cmd+O` / `Ctrl+O` для локальной папки, `Cmd+Shift+O` / `Ctrl+Shift+O` для SSH-кластера или облачного бакета, либо просто перетащите папку в окно.
3. **Перетащите съёмку в окно просмотра** и листайте инлайны, кросслайны, временные срезы (Z-срезы) или переключитесь в **3D**.

Пройдите пошаговое руководство [Первая съёмка за 5 минут](docs/get-started/first-survey.ru.md).

## С чем работает

- **Сейсмические форматы:** SEG-Y (Big- и Little-endian, нестандартные байты заголовков), Zarr и MDIO — [подробнее](docs/reference/formats-segy.ru.md)
- **Локальные и сетевые диски:** диски ноутбука, внешние SSD, Lustre / NFS
- **Удалённые кластеры:** прямое подключение по SSH / SFTP — [руководство](docs/workflows/hpc-cluster.ru.md)
- **Облачные хранилища:** Amazon S3, Yandex Cloud, Google Cloud Storage, HTTPS — [руководство](docs/workflows/cloud-storage.ru.md)

## Документация

- [Начало работы](docs/get-started/install.ru.md) — Установка, руководство за 5 минут и обзор интерфейса
- [Рабочие процессы](docs/workflows/segy-geometry.ru.md) — Настройка байтов SEG-Y, HPC по SSH, облако, сравнение прогонов, 4D Live, QC трасс
- [Справочник](docs/reference/formats-segy.ru.md) — Форматы, байты SEG-Y, настройки, горячие клавиши и трекпад, глоссарий
- [Помощь](docs/help/troubleshooting.ru.md) — Устранение неполадок и FAQ, конфиденциальность и безопасность данных

Локальный предпросмотр полной документации на порту `4400`:

```bash
make docs-serve
# или: ./scripts/serve-docs.sh
```

## Для разработчиков

Написано на Rust (`eframe` / `egui`, `tokio`, `zarrs`, `object_store`, `openssh-sftp-client`). См. [Архитектура](docs/developers/architecture.ru.md), [Сборка из исходного кода](docs/developers/build-from-source.ru.md) и [Участие в разработке](docs/developers/contributing.ru.md).

## Источники данных и лицензия

- Открытые сейсмические наборы данных, используемые в руководствах и примерах: **Netherlands Offshore F3 Block** (dGB Earth Sciences / NLOG, CC BY-SA) и **Volve** (Equinor и бывшие партнёры по лицензии Volve, Equinor Open Data Licence).
- Simple Seismic Viewer распространяется под лицензией [MIT License](LICENSE).
