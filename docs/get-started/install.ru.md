# Установка Simple Seismic Viewer

Simple Seismic Viewer распространяется как единое автономное приложение для **macOS**, **Windows** и **Linux** — не требуется окружение Python, база данных или установка серверной части на кластере.

Скачайте последний архив релиза для вашей операционной системы со [страницы релизов](https://github.com/sultanovmuratfff-glitch/simple-seismic-viewer/releases).

=== "macOS"

    1. Скачайте образ диска `.dmg` для вашего Mac:
       - **Apple Silicon (M1 / M2 / M3 / M4):** `SimpleSeismicViewer-<version>-macos-arm64.dmg`
       - **Intel Mac:** `SimpleSeismicViewer-<version>-macos-x86_64.dmg`
       - **Универсальный (Universal):** `SimpleSeismicViewer-<version>-macos-universal.dmg`
    2. Дважды щёлкните по `.dmg` и перетащите **Simple Seismic Viewer.app** в папку **Программы (Applications)**.
    3. Запустите **Simple Seismic Viewer** из «Программ» или через Spotlight.

    !!! note "Предупреждение macOS Gatekeeper при первом запуске"
        Поскольку релизные сборки пока не нотаризованы в Apple, macOS может показать сообщение *«Не удаётся открыть Simple Seismic Viewer, так как не удалось проверить разработчика»*.

        Чтобы разрешить запуск один раз (далее macOS запомнит ваш выбор):

        - **Вариант A (Finder):** щёлкните правой кнопкой мыши по **Simple Seismic Viewer.app** в **Программах** → **Открыть** → нажмите **Открыть** в диалоговом окне.
        - **Вариант B (Терминал):**
          ```bash
          xattr -cr "/Applications/Simple Seismic Viewer.app"
          ```

=== "Windows"

    1. Скачайте `SimpleSeismicViewer-<version>-windows-x86_64.zip` со страницы **Releases**.
    2. Щёлкните правой кнопкой по файлу `.zip` → **Извлечь все...** и выберите любую папку (например, `C:\Tools\SimpleSeismicViewer`).
    3. Дважды щёлкните по `simple-seismic-viewer.exe` для запуска.

    !!! tip "Windows SmartScreen"
        Если Windows Defender SmartScreen запросит подтверждение при первом запуске, нажмите **Подробнее** → **Выполнить в любом случае**.

=== "Linux"

    1. Скачайте `SimpleSeismicViewer-<version>-linux-x86_64.tar.gz` (или `linux-arm64.tar.gz` для рабочих станций ARM).
    2. Распакуйте и запустите:
       ```bash
       tar -xzf SimpleSeismicViewer-*-linux-*.tar.gz
       ./simple-seismic-viewer
       ```
    3. При желании переместите исполняемый файл в `PATH`:
       ```bash
       mv simple-seismic-viewer ~/.local/bin/
       ```

## Системные требования

- **Операционная система:** macOS 12+, Windows 10/11 (64-бит) или любая современная десктопная система Linux (X11 или Wayland с поддержкой OpenGL 3.3+).
- **Память:** 4 ГБ ОЗУ более чем достаточно — даже для съёмок свыше 100 ГБ, так как загружаются только просматриваемые срезы.
- **Для доступа к HPC-кластерам:** стандартный OpenSSH (`ssh`), установленный в системе (уже встроен в macOS, Windows 10/11 и Linux).

## Следующий шаг

Готовы открыть свой первый куб? Переходите к руководству [Первая съёмка за 5 минут](first-survey.md).

!!! info "Сборка из исходного кода"
    Если вы предпочитаете собрать приложение самостоятельно, см. [Сборка из исходного кода](../developers/build-from-source.md).
