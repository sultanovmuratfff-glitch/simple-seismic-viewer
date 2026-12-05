---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Открывайте, исследуйте и сравнивайте <strong>2D, 3D и 4D сейсмические съёмки</strong> за считанные секунды — на ноутбуке, HPC-кластере или в облачном хранилище.
</p>

<div class="ssv-hero-actions" markdown>
[Скачать и установить](get-started/install.md){ .md-button .md-button--primary }
[Первая съёмка за 5 минут](get-started/first-survey.md){ .md-button }
</div>

![3D-просмотр сейсмического куба в Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Большие данные без ожидания**

    ---

    Мгновенно открывайте съёмки объёмом от 100 ГБ. С диска или по сети считывается только тот срез, на который вы смотрите прямо сейчас.

    [:octicons-arrow-right-24: Поддерживаемые форматы](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Кластер и облако без копирования**

    ---

    Просматривайте съёмки напрямую на HPC-кластере или в облачном хранилище, не скачивая терабайты на ноутбук.

    [:octicons-arrow-right-24: Просмотр данных на HPC-кластере](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Сравнение, анимация и QC за секунды**

    ---

    Сравнивайте два прогона обработки шторкой, наблюдайте за эволюцией итераций FWI/RTM в 4D и проверяйте форму волны и спектр любой сейсмотрассы.

    [:octicons-arrow-right-24: Сравнение двух прогонов](workflows/compare-runs.md)

</div>

## Для кого создано

- **Геофизиков-обработчиков**, проверяющих результаты миграции, тесты шумоподавления и геометрию съёмки прямо на кластере.
- **Исследователей в области FWI и сейсмических изображений**, отслеживающих обновление скоростной модели и волновых полей по итерациям в 4D.
- **Интерпретаторов**, выполняющих быстрый контроль качества (QC) поставок SEG-Y перед загрузкой в тяжёлый интерпретационный комплекс.
- **Студентов и преподавателей**, изучающих открытые сейсмические съёмки на macOS, Windows и Linux.

## С чем работает

- **Сейсмические форматы:** SEG-Y, Zarr и MDIO — см. [Форматы и байты заголовков SEG-Y](reference/formats-segy.md)
- **Локальные и сетевые хранилища:** диски ноутбука, внешние SSD и кластерные файловые системы (Lustre, NFS)
- **Удалённые кластеры:** прямой доступ по SSH / SFTP — см. [Просмотр данных на HPC-кластере](workflows/hpc-cluster.md)
- **Облачные хранилища:** Amazon S3, Yandex Cloud, Google Cloud Storage и HTTPS — см. [Открытие данных из облачного хранилища](workflows/cloud-storage.md)
