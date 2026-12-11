#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
bash "$ROOT/sdk-build/fern/build.sh"

diff -qr "$ROOT/sdk-build/fern/generated/src" "$ROOT/src" || {
  status=$?
  # Temporary release-branch diagnostic: export the exact generated file.
  # Preserve the failure; remove this diagnostic after materializing the output.
  candidate="$ROOT/sdk-build/fern/generated/src/config.rs"
  if [[ -f "$candidate" ]]; then
    printf "FERN_RELEASE_CONFIG_SHA256="
    sha256sum "$candidate" | cut -d " " -f 1
    printf "FERN_RELEASE_CONFIG_BASE64="
    base64 -w0 "$candidate"
    printf "\n"
  fi
  exit "$status"
}
cmp \
  "$ROOT/sdk-build/fern/inventory.candidate.json" \
  "$ROOT/sdk-build/fern/inventory.json"
