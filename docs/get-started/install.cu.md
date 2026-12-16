# Установка Simple Seismic Viewer

Simple Seismic Viewer разпрострањаје се како једна самостаљна програма за **macOS**, **Windows** и **Linux** — не трєбује се окружење Python, база даных ни серверна установка на вашем кластеру.

Скачајте послєдњи архив релиза за вашу операцијну систему со страницы [Релизы](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Скачајте образ диска `.dmg` за ваш Mac:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Universal:** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Дважды кликните `.dmg` и превлєките **Simple Seismic Viewer.app** у папку **Applications**.
    3. Запустите **Simple Seismic Viewer** из Applications или через Spotlight.

    !!! note "Увєдомљење macOS Gatekeeper при первом запуску"
        Понеже релизне сборкы јешче не пројшли нотаризацију Apple, macOS може показати сообшчење *«Simple Seismic Viewer cannot be opened because the developer cannot be verified»*.

        Да бы отворити програму једны раз (послє того macOS запомни ваш выбор):

        - **Варијант A (Finder):** Кликните правој кнопкој на **Simple Seismic Viewer.app** у **Applications** → **Open** → натисните **Open** у дијалогу.
        - **Варијант B (Терминал):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Скачајте `SimpleSeismicViewer-<version>-windows-x86_64.zip` со страницы **Релизы**.
    2. Кликните правој кнопкој на фајл `.zip` → **Извлєкти всє...** (Extract All...) и изберите љубу папку (например, `C:\Tools\SimpleSeismicViewer`).
    3. Дважды кликните `simple-seismic-viewer.exe` за запуск.

    !!! tip "Windows SmartScreen"
        Јесли Windows Defender SmartScreen запроси подтверждење при первом запуску, кликните **Подробнєје** (More info) → **Выполнити у љубом случају** (Run anyway).

=== "Linux"

    1. Скачајте `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (или `linux-arm64.tar.gz` за рабоче станције ARM).
    2. Распакујте и запустите:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. По желању перемєстите исполњајемы фајл у ваш `PATH`:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Системне трєбовања

- **Операцијна система:** macOS 12+, Windows 10/11 (64-bit) или љуба современна настољна система Linux (X11 или Wayland с OpenGL 3.3+).
- **Памєть:** 4 ГБ RAM полностью достаточно — даже за сјемкы објемом 100 ГБ и болєје, понеже загружајут се лихо тыје срєзы, кторе вы преглєдајете.
- **За доступ к HPC-кластеру:** стандартны OpenSSH (`ssh`), установлени на вашем компјутеру (уже встројен у macOS, Windows 10/11 и Linux).

## Слєдучи шаг

Готовы отворити свој первы куб? Перејдите к руководству [Ваша перва сјемка за 5 минут](first-survey.md).

!!! info "Сборка из исходников"
    Јесли вы предпочитајете скомпилировати програму самостоятельно, см. [Сборка из исходников](../developers/build-from-source.md).
