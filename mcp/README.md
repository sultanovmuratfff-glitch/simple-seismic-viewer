# Simple Seismic Viewer MCP Server

Лёгкий Python MCP-сервер для автоматического создания переносимых проектов `.ssv-project.json` для **Simple Seismic Viewer**.

## Установка

```bash
pip install -e ./mcp
# или через uv:
uv pip install -e ./mcp
```

## Запуск

```bash
ssv-mcp
```

## Подключение к MCP-клиенту

```json
{
  "mcpServers": {
    "simple-seismic-viewer": {
      "command": "ssv-mcp"
    }
  }
}
```

## Доступные инструменты

- `ssv_inspect_folder(folder)` — сканирует папку с SEG-Y и читает базовые заголовки (`dt_ms`, `ns`, `n_traces`).
- `ssv_create_project(folder, workspaces, series_4d, derived_volumes, active_workspace)` — создаёт `.ssv-project.json` и валидирует его.
- `ssv_add_workspace(folder, name, rows, cols, windows)` — добавляет именованную рабочую область.
- `ssv_create_4d_series(folder, name, frame_names)` — добавляет 4D-серию.
- `ssv_add_derived_volume(folder, name, file_a, file_b, metric)` — добавляет сохраняемый Virtual Diff (`raw`, `abs`, `trace_l1`, `trace_l2`, `trace_rms`).
- `ssv_validate_project(folder)` — проверяет структуру проекта и наличие файлов.
- `ssv_render_previews(folder, output_dir, ssv_binary)` — снимает PNG-скриншоты каждой рабочей области через `--automation`.
