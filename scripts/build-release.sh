#!/usr/bin/env bash
set -euo pipefail

TARGET="all"
VERSION=""
MACOS_ARCH="arm64"
OUT_DIR="dist"

usage() {
  cat <<'EOF'
Usage: build-release.sh [--target <all|linux-x86_64|linux-arm64|windows|macos>] [--version <ver>] [--macos-arch <arm64|x86_64|universal>] [--out <dir>]
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --version)
      VERSION="$2"
      shift 2
      ;;
    --macos-arch)
      MACOS_ARCH="$2"
      shift 2
      ;;
    --out)
      OUT_DIR="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

if [[ -z "${VERSION}" ]]; then
  VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
fi

mkdir -p "${OUT_DIR}"

build_linux_x86_64() {
  docker build \
    -f docker/Dockerfile.linux \
    --build-arg TARGET=x86_64-unknown-linux-gnu \
    --build-arg VERSION="${VERSION}" \
    --output "type=local,dest=${OUT_DIR}" \
    .
}

build_linux_arm64() {
  docker build \
    -f docker/Dockerfile.linux \
    --build-arg TARGET=aarch64-unknown-linux-gnu \
    --build-arg VERSION="${VERSION}" \
    --output "type=local,dest=${OUT_DIR}" \
    .
}

build_windows() {
  docker build \
    -f docker/Dockerfile.windows \
    --build-arg VERSION="${VERSION}" \
    --output "type=local,dest=${OUT_DIR}" \
    .
}

build_macos() {
  "${SCRIPT_DIR}/package-macos.sh" \
    --version "${VERSION}" \
    --arch "${MACOS_ARCH}" \
    --out "${OUT_DIR}"
}

case "${TARGET}" in
  linux-x86_64)
    build_linux_x86_64
    ;;
  linux-arm64)
    build_linux_arm64
    ;;
  windows)
    build_windows
    ;;
  macos)
    build_macos
    ;;
  all)
    build_linux_x86_64
    build_linux_arm64
    build_windows
    if [[ "$(uname -s)" == "Darwin" ]]; then
      build_macos
    else
      echo "Skipping macOS build on non-Darwin host."
    fi
    ;;
  *)
    echo "Unknown target: ${TARGET}" >&2
    usage >&2
    exit 1
    ;;
esac

echo "Release artifacts in ${OUT_DIR}:"
ls -lh "${OUT_DIR}"
