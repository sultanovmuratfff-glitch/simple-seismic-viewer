"""FastMCP server for creating and validating Simple Seismic Viewer projects (.ssv-project.json)."""

from __future__ import annotations

import json
import os
import struct
import subprocess
import tempfile
from pathlib import Path
from typing import Any

from mcp.server.fastmcp import FastMCP

PROJECT_FILENAME = ".ssv-project.json"
PROJECT_VERSION = 1
SEGY_EXTENSIONS = {".sgy", ".segy"}

mcp = FastMCP("simple-seismic-viewer")


def _read_segy_basic_info(path: Path) -> dict[str, Any]:
    """Read basic SEG-Y binary header fields (big-endian or little-endian heuristic)."""
    size = path.stat().st_size
    info: dict[str, Any] = {
        "file_name": path.name,
        "size_bytes": size,
    }
    if size < 3600:
        info["error"] = "File smaller than SEG-Y header (3600 bytes)"
        return info

    with path.open("rb") as f:
        f.seek(3200)
        bin_hdr = f.read(400)

    # bytes 3217-3218: sample interval (us); 3221-3222: samples per trace
    dt_be, = struct.unpack(">H", bin_hdr[16:18])
    ns_be, = struct.unpack(">H", bin_hdr[20:22])
    fmt_be, = struct.unpack(">H", bin_hdr[24:26])

    dt_le, = struct.unpack("<H", bin_hdr[16:18])
    ns_le, = struct.unpack("<H", bin_hdr[20:22])
    fmt_le, = struct.unpack("<H", bin_hdr[24:26])

    if 1 <= fmt_be <= 16 and ns_be > 0:
        dt_us, ns, fmt, endian = dt_be, ns_be, fmt_be, "big"
    elif 1 <= fmt_le <= 16 and ns_le > 0:
        dt_us, ns, fmt, endian = dt_le, ns_le, fmt_le, "little"
    else:
        dt_us, ns, fmt, endian = dt_be, ns_be, fmt_be, "big"

    sample_bytes = 2 if fmt == 3 else (1 if fmt == 8 else 4)
    trace_bytes = 240 + ns * sample_bytes
    n_traces = (size - 3600) // trace_bytes if trace_bytes > 0 else 0

    info.update(
        {
            "endian": endian,
            "format_code": fmt,
            "dt_ms": round(dt_us / 1000.0, 4) if dt_us else None,
            "ns": ns,
            "n_traces": n_traces,
        }
    )
    return info


def _load_or_init_project(folder: Path) -> dict[str, Any]:
    proj_path = folder / PROJECT_FILENAME
    if proj_path.is_file():
        return json.loads(proj_path.read_text(encoding="utf-8"))
    return {
        "version": PROJECT_VERSION,
        "active_workspace": 0,
        "series_4d": [],
        "derived_volumes": [],
        "workspaces": [],
    }


def _save_project(folder: Path, data: dict[str, Any]) -> Path:
    folder.mkdir(parents=True, exist_ok=True)
    proj_path = folder / PROJECT_FILENAME
    proj_path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return proj_path


@mcp.tool()
def ssv_inspect_folder(folder: str) -> dict[str, Any]:
    """Scan a folder for SEG-Y files and return basic metadata for project planning."""
    p = Path(folder).expanduser().resolve()
    if not p.is_dir():
        return {"error": f"Not a directory: {p}"}
    files = sorted(
        f for f in p.iterdir() if f.is_file() and f.suffix.lower() in SEGY_EXTENSIONS
    )
    return {
        "folder": str(p),
        "has_project_file": (p / PROJECT_FILENAME).is_file(),
        "segy_count": len(files),
        "files": [_read_segy_basic_info(f) for f in files],
    }


@mcp.tool()
def ssv_create_project(
    folder: str,
    workspaces: list[dict[str, Any]],
    series_4d: list[dict[str, Any]] | None = None,
    derived_volumes: list[dict[str, Any]] | None = None,
    active_workspace: int = 0,
) -> dict[str, Any]:
    """Create or overwrite `.ssv-project.json` in `folder` and validate it."""
    p = Path(folder).expanduser().resolve()
    data = {
        "version": PROJECT_VERSION,
        "active_workspace": active_workspace,
        "series_4d": series_4d or [],
        "derived_volumes": derived_volumes or [],
        "workspaces": workspaces,
    }
    proj_path = _save_project(p, data)
    validation = ssv_validate_project(str(p))
    return {"project_path": str(proj_path), "validation": validation}


@mcp.tool()
def ssv_add_workspace(
    folder: str,
    name: str,
    rows: int,
    cols: int,
    windows: list[dict[str, Any]],
    col_weights: list[float] | None = None,
    row_weights: list[float] | None = None,
) -> dict[str, Any]:
    """Append a named workspace tab to `.ssv-project.json` in `folder`."""
    p = Path(folder).expanduser().resolve()
    data = _load_or_init_project(p)
    ws = {
        "name": name,
        "rows": rows,
        "cols": cols,
        "col_weights": col_weights or [1.0] * cols,
        "row_weights": row_weights or [1.0] * rows,
        "windows": windows,
    }
    data["workspaces"].append(ws)
    proj_path = _save_project(p, data)
    return {
        "project_path": str(proj_path),
        "workspace_index": len(data["workspaces"]) - 1,
        "validation": ssv_validate_project(str(p)),
    }


@mcp.tool()
def ssv_create_4d_series(folder: str, name: str, frame_names: list[str]) -> dict[str, Any]:
    """Add or update a 4D animation series in `.ssv-project.json`."""
    p = Path(folder).expanduser().resolve()
    data = _load_or_init_project(p)
    series = data.setdefault("series_4d", [])
    series = [s for s in series if s.get("name") != name]
    series.append({"name": name, "frame_names": frame_names})
    data["series_4d"] = series
    proj_path = _save_project(p, data)
    return {"project_path": str(proj_path), "series_count": len(series)}


@mcp.tool()
def ssv_add_derived_volume(
    folder: str,
    name: str,
    file_a: str,
    file_b: str,
    metric: str = "raw",
) -> dict[str, Any]:
    """Add a persisted virtual diff volume (raw, abs, trace_l1, trace_l2, trace_rms)."""
    p = Path(folder).expanduser().resolve()
    data = _load_or_init_project(p)
    derived = data.setdefault("derived_volumes", [])
    derived = [d for d in derived if d.get("name") != name]
    derived.append({"name": name, "metric": metric, "file_a": file_a, "file_b": file_b})
    data["derived_volumes"] = derived
    proj_path = _save_project(p, data)
    return {"project_path": str(proj_path), "derived_count": len(derived)}


@mcp.tool()
def ssv_validate_project(folder: str) -> dict[str, Any]:
    """Validate `.ssv-project.json` structure and check referenced SEG-Y files exist."""
    p = Path(folder).expanduser().resolve()
    proj_path = p / PROJECT_FILENAME
    errors: list[str] = []
    warnings: list[str] = []

    if not proj_path.is_file():
        return {"valid": False, "errors": [f"Missing {proj_path}"], "warnings": []}

    try:
        data = json.loads(proj_path.read_text(encoding="utf-8"))
    except Exception as exc:
        return {"valid": False, "errors": [f"Invalid JSON: {exc}"], "warnings": []}

    workspaces = data.get("workspaces") or []
    if not (1 <= len(workspaces) <= 15):
        errors.append(f"Invalid workspace count {len(workspaces)} (expected 1..15)")

    active = data.get("active_workspace", 0)
    if not (0 <= active < max(1, len(workspaces))):
        errors.append(f"active_workspace {active} out of range for {len(workspaces)} workspaces")

    existing = {f.name for f in p.iterdir() if f.is_file()}
    derived_names = {d.get("name") for d in data.get("derived_volumes") or []}

    for wi, ws in enumerate(workspaces):
        rows = ws.get("rows", 0)
        cols = ws.get("cols", 0)
        if not (1 <= rows <= 20 and 1 <= cols <= 20):
            errors.append(f"Workspace {wi}: invalid grid {rows}x{cols}")
        wins = ws.get("windows") or []
        if not wins or len(wins) > rows * cols:
            errors.append(f"Workspace {wi}: invalid window count {len(wins)} for {rows}x{cols}")
        for win_i, win in enumerate(wins):
            for it in win.get("items") or []:
                fn = it.get("file_name", "")
                if fn and fn not in existing and fn not in derived_names:
                    warnings.append(f"Workspace {wi} window {win_i}: missing file '{fn}'")

    return {"valid": len(errors) == 0, "errors": errors, "warnings": warnings}


@mcp.tool()
def ssv_render_previews(
    folder: str,
    output_dir: str,
    ssv_binary: str = "simple-seismic-viewer",
) -> dict[str, Any]:
    """Run Simple Seismic Viewer with `--automation` to export PNG previews of each workspace."""
    p = Path(folder).expanduser().resolve()
    out = Path(output_dir).expanduser().resolve()
    out.mkdir(parents=True, exist_ok=True)
    data = _load_or_init_project(p)
    workspaces = data.get("workspaces") or []

    steps: list[dict[str, Any]] = [
        {"type": "open_local_folder", "path": str(p)},
        {"type": "wait_idle", "timeout_ms": 20000},
    ]
    pngs: list[str] = []
    for wi, ws in enumerate(workspaces):
        ws_name = (ws.get("name") or f"workspace_{wi + 1}").replace(" ", "_")
        png_path = out / f"{wi + 1:02d}_{ws_name}.png"
        steps.append({"type": "switch_workspace", "index": wi})
        steps.append({"type": "wait_frames", "count": 4})
        steps.append({"type": "save_screenshot", "path": str(png_path)})
        pngs.append(str(png_path))

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as tf:
        json.dump({"timeout_secs": 90, "steps": steps}, tf, indent=2)
        script_path = tf.name

    try:
        proc = subprocess.run(
            [ssv_binary, "--automation", script_path],
            capture_output=True,
            text=True,
            timeout=120,
        )
        return {
            "returncode": proc.returncode,
            "screenshots": [f for f in pngs if Path(f).is_file()],
            "stderr": proc.stderr[-2000:],
        }
    except FileNotFoundError:
        return {"error": f"Binary not found: {ssv_binary}"}
    finally:
        try:
            os.unlink(script_path)
        except OSError:
            pass


def main() -> None:
    mcp.run()


if __name__ == "__main__":
    main()
