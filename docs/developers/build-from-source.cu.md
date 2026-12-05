# Сборка из исходников

Simple Seismic Viewer јест стандартно рабоче пространство Cargo (Rust edition 2021).

## Требовања

- **Инструментариј Rust:** Установите через [rustup](https://rustup.rs/) (рекомендованы стабилны Rust 1.85+).
- **Инструменты сборки C/C++** (требујут се кодеком сжатија `zfp` унутри `zarrs`):
  - **macOS:** `xcode-select --install` и `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (набор C++) + `cmake`

## Сборка и запуск

```bash
cargo build --release --locked
cargo run --release
```

## Команды провєркы

Выполните всє провєркы пред отсылкој Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Локалны предпросмотр документације

Документација собираје се с помочју **MkDocs Material**. Вспомогательны скрипт автоматически настраиваје изолировано окружење `.venv-docs` и запускаје сервер на порту `4400`:

```bash
make docs-serve
# или:
./scripts/serve-docs.sh
```

За запуск строгој провєркы сборки (завершаје се ошибкој при битых ссыљках или ошибках навигације):

```bash
make docs-build
```

## Миграција с `ViscopuppyViewer`

Јесли вы ранєје запускали старєјше сборкы `ViscopuppyViewer`, Simple Seismic Viewer при первом запуску автоматически выполнит једнократну безопасну миграцију `config_v2.txt`, `profiles.json`, дисковога кеша и секретов из сврзкы кључев ОС.
