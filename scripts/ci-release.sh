#!/usr/bin/env bash
set -euo pipefail

# Portable release helper supporting both Gitea Actions and GitHub Actions.
# Required env:
#   GITHUB_TOKEN
#   GITHUB_API_URL
#   GITHUB_REPOSITORY

if [[ -z "${GITHUB_TOKEN:-}" || -z "${GITHUB_API_URL:-}" || -z "${GITHUB_REPOSITORY:-}" ]]; then
  echo "Error: GITHUB_TOKEN, GITHUB_API_URL, and GITHUB_REPOSITORY must be set." >&2
  exit 1
fi

IS_GITEA=false
if [[ "${GITEA_ACTIONS:-}" == "true" ]]; then
  IS_GITEA=true
fi

API_BASE="${GITHUB_API_URL%/}/repos/${GITHUB_REPOSITORY}"
AUTH_HEADER="Authorization: Bearer ${GITHUB_TOKEN}"
if [[ "${IS_GITEA}" == "true" ]]; then
  AUTH_HEADER="Authorization: token ${GITHUB_TOKEN}"
fi

norm_bool() {
  case "${1:-false}" in
    true|True|TRUE|1|yes) echo "true" ;;
    *) echo "false" ;;
  esac
}

api_request() {
  local method="$1"
  local url="$2"
  local body="${3:-}"
  if [[ -n "${body}" ]]; then
    curl -sS -w '\n%{http_code}' -X "${method}" \
      -H "${AUTH_HEADER}" \
      -H "Accept: application/json" \
      -H "Content-Type: application/json" \
      -d "${body}" \
      "${url}"
  else
    curl -sS -w '\n%{http_code}' -X "${method}" \
      -H "${AUTH_HEADER}" \
      -H "Accept: application/json" \
      "${url}"
  fi
}

cmd="${1:-}"
shift || true

case "${cmd}" in
  prepare)
    TAG="${1:?tag required}"
    DRAFT="$(norm_bool "${2:-false}")"
    PRERELEASE="$(norm_bool "${3:-false}")"
    TARGET_COMMIT="${GITHUB_SHA:-main}"

    resp="$(api_request GET "${API_BASE}/releases/tags/${TAG}")"
    code="${resp##*$'\n'}"
    body="${resp%$'\n'*}"

    if [[ "${code}" == "200" ]]; then
      release_id="$(printf '%s' "${body}" | jq -r '.id')"
    elif [[ "${code}" == "404" ]]; then
      VERSION="${TAG#v}"
      RELEASE_BODY=""
      if [[ -f "CHANGELOG.md" ]]; then
        RELEASE_BODY="$(awk -v ver="${VERSION}" '
          $0 ~ "^## \\[" ver "\\]" { found=1; next }
          found && /^## \[/ { exit }
          found { print }
        ' CHANGELOG.md)"
        if [[ -z "${RELEASE_BODY//[$'\t\r\n ']}" ]]; then
          RELEASE_BODY="$(awk '
            /^## \[Unreleased\]/ { found=1; next }
            found && /^## \[/ { exit }
            found { print }
          ' CHANGELOG.md)"
        fi
      fi
      if [[ -z "${RELEASE_BODY//[$'\t\r\n ']}" ]]; then
        RELEASE_BODY="Release ${TAG} of Simple Seismic Viewer."
      else
        RELEASE_BODY="${RELEASE_BODY}

---
Full changelog: [CHANGELOG.md](https://github.com/${GITHUB_REPOSITORY}/blob/main/CHANGELOG.md)"
      fi
      payload="$(jq -nc \
        --arg tag "${TAG}" \
        --arg name "Simple Seismic Viewer ${TAG}" \
        --arg target "${TARGET_COMMIT}" \
        --arg body "${RELEASE_BODY}" \
        --argjson prerelease "${PRERELEASE}" \
        '{tag_name: $tag, target_commitish: $target, name: $name, body: $body, draft: true, prerelease: $prerelease}')"
      create_resp="$(api_request POST "${API_BASE}/releases" "${payload}")"
      create_code="${create_resp##*$'\n'}"
      create_body="${create_resp%$'\n'*}"
      if [[ "${create_code}" != "201" && "${create_code}" != "200" ]]; then
        echo "Failed to create release (HTTP ${create_code}): ${create_body}" >&2
        exit 1
      fi
      release_id="$(printf '%s' "${create_body}" | jq -r '.id')"
    else
      echo "Failed to query release tag ${TAG} (HTTP ${code}): ${body}" >&2
      exit 1
    fi

    echo "Prepared release ${TAG} (id=${release_id}, target_draft=${DRAFT})"
    if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
      echo "release_id=${release_id}" >> "${GITHUB_OUTPUT}"
    fi
    ;;

  upload)
    RELEASE_ID="${1:?release_id required}"
    shift
    if [[ $# -eq 0 ]]; then
      echo "No files provided to upload." >&2
      exit 1
    fi

    assets_resp="$(api_request GET "${API_BASE}/releases/${RELEASE_ID}/assets")"
    assets_code="${assets_resp##*$'\n'}"
    assets_body="${assets_resp%$'\n'*}"
    if [[ "${assets_code}" != "200" ]]; then
      echo "Failed to list release assets (HTTP ${assets_code}): ${assets_body}" >&2
      exit 1
    fi

    if [[ "${IS_GITEA}" == "true" ]]; then
      UPLOAD_BASE="${API_BASE}/releases/${RELEASE_ID}/assets"
    else
      if [[ "${GITHUB_API_URL}" == "https://api.github.com" ]]; then
        UPLOAD_BASE="https://uploads.github.com/repos/${GITHUB_REPOSITORY}/releases/${RELEASE_ID}/assets"
      else
        UPLOAD_BASE="${GITHUB_API_URL%/}/repos/${GITHUB_REPOSITORY}/releases/${RELEASE_ID}/assets"
      fi
    fi

    for file in "$@"; do
      [[ -f "${file}" ]] || continue
      filename="$(basename "${file}")"
      existing_id="$(printf '%s' "${assets_body}" | jq -r --arg name "${filename}" '.[] | select(.name == $name) | .id' | head -n 1)"
      if [[ -n "${existing_id}" ]]; then
        del_resp="$(api_request DELETE "${API_BASE}/releases/${RELEASE_ID}/assets/${existing_id}")"
        del_code="${del_resp##*$'\n'}"
        if [[ "${del_code}" != "204" && "${del_code}" != "200" ]]; then
          echo "Warning: failed to delete existing asset ${filename} (HTTP ${del_code})" >&2
        fi
      fi

      echo "Uploading ${filename}..."
      if [[ "${IS_GITEA}" == "true" ]]; then
        up_resp="$(curl -sS -w '\n%{http_code}' -X POST \
          -H "${AUTH_HEADER}" \
          -F "attachment=@${file}" \
          "${UPLOAD_BASE}?name=${filename}")"
      else
        up_resp="$(curl -sS -w '\n%{http_code}' -X POST \
          -H "${AUTH_HEADER}" \
          -H "Content-Type: application/octet-stream" \
          --data-binary "@${file}" \
          "${UPLOAD_BASE}?name=${filename}")"
      fi
      up_code="${up_resp##*$'\n'}"
      up_body="${up_resp%$'\n'*}"
      if [[ "${up_code}" != "201" && "${up_code}" != "200" ]]; then
        echo "Failed to upload ${filename} (HTTP ${up_code}): ${up_body}" >&2
        exit 1
      fi
    done
    ;;

  finalize)
    RELEASE_ID="${1:?release_id required}"
    DRAFT="$(norm_bool "${2:-false}")"
    PRERELEASE="$(norm_bool "${3:-false}")"
    payload="$(jq -nc --argjson draft "${DRAFT}" --argjson prerelease "${PRERELEASE}" '{draft: $draft, prerelease: $prerelease}')"
    patch_resp="$(api_request PATCH "${API_BASE}/releases/${RELEASE_ID}" "${payload}")"
    patch_code="${patch_resp##*$'\n'}"
    patch_body="${patch_resp%$'\n'*}"
    if [[ "${patch_code}" != "200" ]]; then
      echo "Failed to finalize release ${RELEASE_ID} (HTTP ${patch_code}): ${patch_body}" >&2
      exit 1
    fi
    echo "Finalized release id=${RELEASE_ID} (draft=${DRAFT}, prerelease=${PRERELEASE})"
    ;;

  *)
    echo "Usage: ci-release.sh <prepare|upload|finalize> ..." >&2
    exit 1
    ;;
esac
