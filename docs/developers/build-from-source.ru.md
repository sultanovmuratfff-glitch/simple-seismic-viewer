# Сборка из исходного кода

Simple Seismic Viewer — это стандартный Cargo-проект (Rust 2021 edition).

## Необходимые инструменты

- **Инструментарий Rust:** установите через [rustup](https://rustup.rs/) (рекомендуется стабильный Rust 1.85+).
- **Инструменты сборки C/C++** (требуются для кодека сжатия `zfp` внутри `zarrs`):
  - **macOS:** `xcode-select --install` и `cmake` (`brew install cmake`)
  - **Linux (Debian/Ubuntu):** `sudo apt install build-essential cmake pkg-config libgtk-3-dev libsecret-1-dev`
  - **Windows:** Visual Studio Build Tools (компонент C++) + `cmake`

## Сборка и запуск

```bash
cargo build --release --locked
cargo run --release
```

## Команды проверки

Запустите все проверки перед отправкой Pull Request:

```bash
cargo check
cargo test
cargo clippy --all-targets
```

## Локальный предпросмотр документации

Документация собирается с помощью **MkDocs Material**. Вспомогательный скрипт автоматически создаёт изолированное окружение `.venv-docs` и запускает сервер на порту `4400`:

```bash
make docs-serve
# или:
./scripts/serve-docs.sh
```

Для строгой проверки сборки (завершается с ошибкой при битых ссылках или ошибках навигации):

```bash
make docs-build
```

## Миграция с `ViscopuppyViewer`

Если вы ранее использовали старые сборки `ViscopuppyViewer`, Simple Seismic Viewer при первом запуске автоматически выполнит однократную безопасную миграцию `config_v2.txt`, `profiles.json`, дискового кэша и секретов из системного хранилища ключей ОС.
