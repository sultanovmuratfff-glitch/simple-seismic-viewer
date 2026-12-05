---
hide:
  - navigation
  - toc
---

<div class="ssv-hero" markdown>

![Simple Seismic Viewer](assets/logo-badge.png){ width="84" }

# Simple Seismic Viewer

<p class="ssv-tagline">
Отварајте, изслєдујте и сравнивајте <strong>2D, 3D и 4D сєјсмичне сјемкы</strong> за секунды — на својем ноутбуку, HPC-кластеру или у облачном хранилишчу.
</p>

<div class="ssv-hero-actions" markdown>
[Скачати и установити](get-started/install.md){ .md-button .md-button--primary }
[Ваша перва сјемка за 5 минут](get-started/first-survey.md){ .md-button }
</div>

![3D сєјсмичны преглєд у Simple Seismic Viewer](assets/3d-cube.png)

</div>

<div class="grid cards" markdown>

-   :material-flash-outline:{ .lg .middle } **Велике дане, без чекања**

    ---

    Отварајте сјемкы објемом 100 ГБ и болєје мгновенно. С диска или мрєжи читаје се лихо тој срєз, на кторы вы смотрите.

    [:octicons-arrow-right-24: Поддрживане форматы](reference/formats-segy.md)

-   :material-server-network:{ .lg .middle } **Ваш кластер и облако, без копировања**

    ---

    Преглєдајте сјемкы прємо на HPC-кластеру или у облачном хранилишчу, не скачивајучи терабајты на свој ноутбук.

    [:octicons-arrow-right-24: Преглєд даных на HPC-кластеру](workflows/hpc-cluster.md)

-   :material-layers-triple-outline:{ .lg .middle } **Сравнење, анимација и QC за секунды**

    ---

    Сравнивајте два запуска обработкы завєсој, набљудајте за еволуцијој итерациј FWI/RTM у 4D и провєрјајте форму сигнала и спектр љубој трасы.

    [:octicons-arrow-right-24: Сравнити два запуска](workflows/compare-runs.md)

</div>

## За кого створено

- **Геофизиков-обработчиков**, кторе провєрјајут миграције, тесты шумоподављења и геометрију сјемкы прємо на кластеру.
- **Изслєдоватељев изображења и FWI**, кторе набљудајут за обновљењем скоростных модељев и волновыми пољами по итерацијам у 4D.
- **Интерпретаторов**, кторе провєрјајут качество поставок SEG-Y перед загрузкој у полны пакет интерпретације.
- **Студентов и преподаватељев**, кторе изслєдујут отворене сєјсмичне сјемкы на macOS, Windows или Linux.

## Поддрживаје

- **Сєјсмичне форматы:** SEG-Y, Zarr и MDIO — см. [Форматы и бајты заглавјев SEG-Y](reference/formats-segy.md)
- **Локалне и сетеве хранилишча:** дискы ноутбука, внєшне SSD и кластерне фајлове системы (Lustre, NFS)
- **Удаљене кластеры:** прємы доступ SSH / SFTP — см. [Преглєд даных на HPC-кластеру](workflows/hpc-cluster.md)
- **Облачне хранилишча:** Amazon S3, Yandex Cloud, Google Cloud Storage и HTTPS — см. [Отварање даных из облачнога хранилишча](workflows/cloud-storage.md)
