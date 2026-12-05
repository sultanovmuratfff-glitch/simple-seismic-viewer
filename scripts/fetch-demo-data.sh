#!/usr/bin/env bash
set -euo pipefail

# Verify & prepare open seismic datasets (F3 Netherlands & Volve) for local documentation
# media generation without committing any seismic files to git.

SEISMIC_ROOT="${DEMO_DATA_DIR:-${HOME}/Seismic}"
F3_DIR="${SEISMIC_ROOT}/F3_Netherlands"
VOLVE_DIR="${SEISMIC_ROOT}/Volve"

echo "Checking open seismic datasets under: ${SEISMIC_ROOT}"
echo

check_dir() {
  local label="$1"
  local dir="$2"
  if [[ -d "${dir}" ]] && find "${dir}" -maxdepth 2 \( -iname "*.sgy" -o -iname "*.segy" -o -iname "*.zarr" -o -iname "*.mdio" \) | grep -q .; then
    echo "[OK] ${label}: found in ${dir}"
    find "${dir}" -maxdepth 2 \( -iname "*.sgy" -o -iname "*.segy" \) -exec ls -lh {} + 2>/dev/null || true
    return 0
  else
    echo "[MISSING] ${label}: not found in ${dir}"
    return 1
  fi
}

F3_OK=0
VOLVE_OK=0
check_dir "F3 Netherlands (3D marine)" "${F3_DIR}" && F3_OK=1 || true
check_dir "Volve (3D comparison runs)" "${VOLVE_DIR}" && VOLVE_OK=1 || true

echo
if [[ "${F3_OK}" -eq 0 ]]; then
  cat <<EOF
To download F3 Netherlands (dGB Earth Sciences / NLOG, CC BY-SA):
  1. Visit https://terranubis.com/datainfo/F3-Demo-2023 (or NLOG.nl)
  2. Export/place the 3D SEG-Y volume(s) into:
     ${F3_DIR}/

EOF
fi

if [[ "${VOLVE_OK}" -eq 0 ]]; then
  cat <<EOF
To download a Volve 3D seismic subset (Equinor Open Data Licence):
  1. Accept the Equinor Open Data Licence on Databricks Marketplace via equinor.com/energy/volve-data-sharing
  2. Download 1-2 PSDM stacks (SEG-Y) into:
     ${VOLVE_DIR}/

EOF
fi

if [[ "${F3_OK}" -eq 1 ]]; then
  echo "Ready! Run ./scripts/generate-docs-media.sh --data-dir \"${F3_DIR}\" --skip-4d"
else
  echo "Note: ./scripts/generate-docs-media.sh --skip-4d will fall back to the built-in synthetic 3D survey until real data is placed in ${F3_DIR}."
fi
