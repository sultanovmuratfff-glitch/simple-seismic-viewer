#!/usr/bin/env bash
set -euo pipefail

# Build or serve Simple Seismic Viewer documentation (MkDocs Material) on port 4400
# (avoiding port 3000 when local Gitea is running).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

PORT="4400"
BUILD_ONLY=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --build)
      BUILD_ONLY=1
      shift
      ;;
    --port|-p)
      PORT="$2"
      shift 2
      ;;
    *)
      echo "Usage: $0 [--build] [--port PORT]" >&2
      exit 1
      ;;
  esac
done

run_mkdocs() {
  if [[ -x "${ROOT_DIR}/.venv-docs/bin/mkdocs" ]]; then
    "${ROOT_DIR}/.venv-docs/bin/mkdocs" "$@"
  elif command -v mkdocs >/dev/null 2>&1; then
    mkdocs "$@"
  elif command -v uv >/dev/null 2>&1; then
    uv venv "${ROOT_DIR}/.venv-docs" >/dev/null
    uv pip install --python "${ROOT_DIR}/.venv-docs/bin/python" -r "${ROOT_DIR}/docs/requirements.txt" >/dev/null
    "${ROOT_DIR}/.venv-docs/bin/mkdocs" "$@"
  else
    python3 -m venv "${ROOT_DIR}/.venv-docs"
    "${ROOT_DIR}/.venv-docs/bin/pip" install -q -r "${ROOT_DIR}/docs/requirements.txt"
    "${ROOT_DIR}/.venv-docs/bin/mkdocs" "$@"
  fi
}

if [[ "${BUILD_ONLY}" -eq 1 ]]; then
  run_mkdocs build --strict
else
  echo "Serving documentation at http://127.0.0.1:${PORT}/"
  run_mkdocs serve -a "127.0.0.1:${PORT}"
fi
