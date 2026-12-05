#!/usr/bin/env bash
set -euo pipefail

# Reproducible script to capture clean, high-resolution UI screenshots and GIFs
# for Simple Seismic Viewer documentation (docs/assets/).
#
# Usage:
#   ./scripts/generate-docs-media.sh [--data-dir PATH] [--skip-4d]
#
# If --data-dir (or ~/Seismic/F3_Netherlands) contains real open SEG-Y/Zarr/MDIO data,
# it is used for the 2D, 3D, Headers, Remote, and Compare screenshots. Otherwise the
# built-in --export-showcase-3d generator is used under a clean ~/Seismic/North_Sea_Survey path.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

ASSETS_DIR="docs/assets"
mkdir -p "${ASSETS_DIR}"

DATA_DIR=""
SKIP_4D=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --data-dir)
      DATA_DIR="$2"
      shift 2
      ;;
    --skip-4d)
      SKIP_4D=1
      shift
      ;;
    *)
      echo "Usage: $0 [--data-dir PATH] [--skip-4d]" >&2
      exit 1
      ;;
  esac
done

echo "Building release binary..."
cargo build --release --locked

BIN="target/release/simple-seismic-viewer"
if [[ ! -x "${BIN}" ]]; then
  echo "Error: ${BIN} not found after build." >&2
  exit 1
fi

WORK_DIR="$(mktemp -d)"
CREATED_DEMO_DIR=""
cleanup() {
  rm -rf "${WORK_DIR}"
  if [[ -n "${CREATED_DEMO_DIR}" && -d "${CREATED_DEMO_DIR}" ]]; then
    rm -rf "${CREATED_DEMO_DIR}"
  fi
}
trap cleanup EXIT

CFG_3D="${WORK_DIR}/cfg_3d"
CFG_4D="${WORK_DIR}/cfg_4d"
FRAMES_3D="${WORK_DIR}/frames_3d"
FRAMES_4D="${WORK_DIR}/frames_4d"
mkdir -p "${CFG_3D}" "${CFG_4D}" "${FRAMES_3D}" "${FRAMES_4D}"

# Resolve 3D survey folder (real F3/Volve data if available, else clean ~/Seismic/North_Sea_Survey)
if [[ -z "${DATA_DIR}" && -d "${HOME}/Seismic/F3_Netherlands" ]] && \
   find "${HOME}/Seismic/F3_Netherlands" -maxdepth 2 \( -iname "*.sgy" -o -iname "*.segy" \) | grep -q .; then
  DATA_DIR="${HOME}/Seismic/F3_Netherlands"
fi

if [[ -n "${DATA_DIR}" ]]; then
  DEMO_3D_DIR="${DATA_DIR}"
  echo "Using real seismic data directory: ${DEMO_3D_DIR}"
else
  DEMO_3D_DIR="${HOME}/Seismic/North_Sea_Survey"
  if [[ ! -d "${DEMO_3D_DIR}" ]]; then
    mkdir -p "${DEMO_3D_DIR}"
    CREATED_DEMO_DIR="${DEMO_3D_DIR}"
  fi
  echo "Generating ~311 MB synthetic 3D marine SEG-Y volume in ${DEMO_3D_DIR}..."
  "${BIN}" --export-showcase-3d "${DEMO_3D_DIR}/north_sea_basin_3d.sgy"
fi

# Isolated demo SSH config & saved profiles so personal ~/.ssh/config is never shown
MOCK_SSH_CONFIG="${WORK_DIR}/demo_ssh_config"
cat > "${MOCK_SSH_CONFIG}" <<'SSHEOF'
Host hpc-lustre-cluster
    HostName login.hpc-seismic.org
    User geophysicist
    ProxyJump bastion.hpc-seismic.org

Host gpu-fwi-node01
    HostName gpu01.internal.cluster
    User researcher

Host archive-nas
    HostName 10.24.0.15
    User seismic
SSHEOF
export SSV_SSH_CONFIG="${MOCK_SSH_CONFIG}"

cat > "${CFG_3D}/profiles.json" <<'PROFEOF'
{
  "profiles": [
    {
      "id": "ssh_sftp_hpc_lustre",
      "name": "HPC Lustre SurveyVault",
      "kind": "Sftp",
      "uri": "",
      "endpoint": "",
      "region": "",
      "access_key_id": "",
      "service_account_path": "",
      "skip_signature": false,
      "allow_http": false,
      "virtual_hosted_style": false,
      "sftp_host": "hpc-lustre-cluster",
      "sftp_user": "geophysicist",
      "sftp_port": 22,
      "sftp_remote_path": "/lustre/projects/north_sea_3d/",
      "sftp_identity_file": "~/.ssh/id_ed25519",
      "sftp_proxy_jump": "bastion.hpc-seismic.org",
      "sftp_ssh_config_path": "",
      "has_keychain_secret": false
    },
    {
      "id": "s3_north_sea_cloud",
      "name": "North Sea Cloud Zarr/SEG-Y",
      "kind": "S3",
      "uri": "s3://seismic-surveys-eu/north-sea-block-f3/",
      "endpoint": "https://s3.eu-central-1.amazonaws.com",
      "region": "eu-central-1",
      "access_key_id": "AKIAIOSFODNN7EXAMPLE",
      "service_account_path": "",
      "skip_signature": false,
      "allow_http": false,
      "virtual_hosted_style": true,
      "sftp_host": "",
      "sftp_user": "",
      "sftp_port": 22,
      "sftp_remote_path": "",
      "sftp_identity_file": "",
      "sftp_proxy_jump": "",
      "sftp_ssh_config_path": "",
      "has_keychain_secret": true
    },
    {
      "id": "gcs_fwi_models",
      "name": "GCS Velocity Models Archive",
      "kind": "Gcs",
      "uri": "gs://geophysics-archive/fwi-iterations/",
      "endpoint": "",
      "region": "",
      "access_key_id": "",
      "service_account_path": "",
      "skip_signature": false,
      "allow_http": false,
      "virtual_hosted_style": false,
      "sftp_host": "",
      "sftp_user": "",
      "sftp_port": 22,
      "sftp_remote_path": "",
      "sftp_identity_file": "",
      "sftp_proxy_jump": "",
      "sftp_ssh_config_path": "",
      "has_keychain_secret": false
    }
  ]
}
PROFEOF

DEMO_4D_DIR="${WORK_DIR}/fwi_4d_60_iters"
mkdir -p "${DEMO_4D_DIR}"
if [[ "${SKIP_4D}" -eq 0 ]]; then
  echo "Generating 60-iteration 4D SEG-Y series (~3.36 GB)..."
  "${BIN}" --export-showcase-4d "${DEMO_4D_DIR}" 60
fi

python3 - "${WORK_DIR}" "${DEMO_3D_DIR}" "${DEMO_4D_DIR}" "${FRAMES_3D}" "${FRAMES_4D}" <<'PYGEN'
import json
import math
import sys
from pathlib import Path

work, d3d, d4d, f3d, f4d = [Path(p) for p in sys.argv[1:6]]

steps_3d = [
    {"type": "open_local_folder", "path": str(d3d)},
    {"type": "wait_idle", "timeout_ms": 30000},
    {"type": "assert_volume_count", "min": 1},
    {"type": "switch_workspace", "index": 0},
    {"type": "add_window", "view": "2d"},
    {"type": "set_colormap", "name": "red_white_blue"},
    {"type": "set_slice_axis", "axis": "inline"},
    {"type": "set_slice_index", "index": 185},
    {"type": "wait_idle", "timeout_ms": 15000},
    {"type": "wait_frames", "count": 5},
    {"type": "save_screenshot", "path": str(f3d / "static_2d.png")},

    # High-res 3D Cutaway Cube screenshot (used on Home & 3D docs)
    {"type": "add_window", "view": "3d"},
    {"type": "set_3d_cutaway", "enabled": True},
    {"type": "set_3d_slices", "inline": 175, "xline": 175, "time": 335},
    {"type": "set_3d_camera", "yaw_deg": 38.0, "pitch_deg": 27.0, "zoom": 1.18},
    {"type": "wait_idle", "timeout_ms": 15000},
    {"type": "wait_frames", "count": 6},
    {"type": "save_screenshot", "path": str(f3d / "static_3d.png")},

    # Remote Command Palette screenshot
    {"type": "open_remote_palette"},
    {"type": "wait_frames", "count": 5},
    {"type": "save_screenshot", "path": str(f3d / "static_remote.png")},
    {"type": "close_remote_palette"},

    # Headers / Structure screenshot (with Geometry & Byte Order)
    {"type": "set_mode", "mode": "headers"},
    {"type": "wait_frames", "count": 5},
    {"type": "save_screenshot", "path": str(f3d / "static_headers.png")},
    {"type": "set_mode", "mode": "workspace"},

    # Compare two processing runs: 1x2 Linked side-by-side workspace (RWB vs Grayscale/Seismic Classic)
    {"type": "switch_workspace", "index": 1},
    {"type": "set_show_sidebar", "visible": True},
    {"type": "set_layout_grid", "rows": 1, "cols": 2},
    {"type": "select_window", "index": 0},
    {"type": "add_window", "view": "2d"},
    {"type": "set_show_subpanel", "visible": True},
    {"type": "set_linked", "linked": True},
    {"type": "set_colormap", "name": "red_white_blue"},
    {"type": "set_slice_axis", "axis": "inline"},
    {"type": "set_slice_index", "index": 185},
    {"type": "select_window", "index": 1},
    {"type": "add_window", "view": "2d"},
    {"type": "set_show_subpanel", "visible": False},
    {"type": "set_linked", "linked": True},
    {"type": "set_colormap", "name": "seismic_classic"},
    {"type": "set_slice_axis", "axis": "inline"},
    {"type": "set_slice_index", "index": 185},
    {"type": "wait_idle", "timeout_ms": 15000},
    {"type": "wait_frames", "count": 6},
    {"type": "save_screenshot", "path": str(f3d / "static_compare.png")},
]

(work / "script_3d.json").write_text(json.dumps({"timeout_secs": 240, "steps": steps_3d}, indent=2))

steps_4d = [
    {"type": "open_local_folder", "path": str(d4d)},
    {"type": "wait_idle", "timeout_ms": 60000},
    {"type": "assert_volume_count", "min": 60, "max": 60},
    {"type": "switch_workspace", "index": 0},
    {"type": "add_window", "view": "3d"},
    {"type": "create_4d_series", "name": "Wavefield_Plume_60"},
    {"type": "set_colormap", "name": "red_white_blue"},
    {"type": "set_3d_cutaway", "enabled": True},
    {"type": "set_show_subpanel", "visible": False},
    {"type": "set_3d_slices", "inline": 112, "xline": 112, "time": 216},
]
for it in range(60):
    yaw = 39.0 + 6.5 * math.sin(2.0 * math.pi * it / 60.0)
    pitch = 28.0 + 2.5 * math.cos(2.0 * math.pi * it / 60.0)
    steps_4d.extend([
        {"type": "set_4d_frame", "index": it},
        {"type": "set_3d_camera", "yaw_deg": round(yaw, 2), "pitch_deg": round(pitch, 2), "zoom": 1.24},
        {"type": "wait_idle", "timeout_ms": 15000},
        {"type": "wait_frames", "count": 3},
        {"type": "save_screenshot", "path": str(f4d / f"iter_{it:03d}.png")},
    ])
(work / "script_4d.json").write_text(json.dumps({"timeout_secs": 600, "steps": steps_4d}, indent=2))
PYGEN

echo "Capturing 2D, 3D, Headers, Remote, and Compare screenshots..."
"${BIN}" --config-dir "${CFG_3D}" --test-script "${WORK_DIR}/script_3d.json"

if [[ "${SKIP_4D}" -eq 0 ]]; then
  echo "Capturing 60-iteration 4D 3D-cutaway animation frames..."
  "${BIN}" --config-dir "${CFG_4D}" --test-script "${WORK_DIR}/script_4d.json"
fi

echo "Optimizing PNGs..."
python3 - "${FRAMES_3D}" "${FRAMES_4D}" "${ASSETS_DIR}" "${SKIP_4D}" <<'PYEOF'
import sys
from pathlib import Path
from PIL import Image

f3d = Path(sys.argv[1])
f4d = Path(sys.argv[2])
out = Path(sys.argv[3])
skip_4d = int(sys.argv[4])

def resize_w(im: Image.Image, target_w: int = 1200) -> Image.Image:
    if im.width <= target_w:
        return im.convert("RGB")
    h = int(round(im.height * (target_w / im.width)))
    return im.convert("RGB").resize((target_w, h), Image.Resampling.LANCZOS)

static_map = {
    "static_2d.png": "2d-exploration.png",
    "static_3d.png": "3d-cube.png",
    "static_headers.png": "headers-structure.png",
    "static_remote.png": "remote-palette.png",
    "static_compare.png": "compare-runs.png",
}
for src_name, dst_name in static_map.items():
    p = f3d / src_name
    if p.exists():
        im = resize_w(Image.open(p), 1200)
        im.save(out / dst_name, "PNG", optimize=True)
        print(f"Wrote {out / dst_name} ({im.size}, {(out / dst_name).stat().st_size // 1024} KiB)")

if not skip_4d:
    iter_paths = sorted(f4d.glob("iter_*.png"))
    if iter_paths:
        iter_rgb = [resize_w(Image.open(p), 1000) for p in iter_paths]
        composite = Image.new("RGB", (1000, iter_rgb[0].height * 3))
        composite.paste(iter_rgb[8], (0, 0))
        composite.paste(iter_rgb[28], (0, iter_rgb[0].height))
        composite.paste(iter_rgb[50], (0, iter_rgb[0].height * 2))
        pal_4d = composite.quantize(colors=256, method=Image.Quantize.MEDIANCUT)
        iter_q = [im.quantize(palette=pal_4d, dither=Image.Dither.NONE) for im in iter_rgb]
        durations = [65] * len(iter_q)
        if len(durations) == 60:
            durations[50] = 180
            durations[59] = 650
        iter_q[0].save(
            out / "4d-animation.gif",
            save_all=True,
            append_images=iter_q[1:],
            duration=durations,
            loop=0,
            optimize=True,
        )
        print(f"Wrote {out / '4d-animation.gif'} ({len(iter_q)} frames, {(out / '4d-animation.gif').stat().st_size // 1024} KiB)")
PYEOF

echo "Done! Assets in ${ASSETS_DIR}:"
ls -lh "${ASSETS_DIR}"
