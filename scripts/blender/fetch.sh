#!/usr/bin/env bash
# Downloads the pinned Blender for Linux into a folder, checks its SHA-256 against
# pins.env, unpacks it and prints the path of the blender binary.
#   scripts/blender/fetch.sh [folder]     (default: .blender)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=pins.env
source "$here/pins.env"
dest="${1:-.blender}"
name="blender-${BLENDER_VERSION}-linux-x64"
binary="$dest/$name/blender"
mkdir -p "$dest"
if [[ ! -x "$binary" ]]; then
  archive="$dest/$name.tar.xz"
  if [[ ! -f "$archive" ]]; then
    curl -fsSL --retry 4 --retry-all-errors --retry-delay 5 -o "$archive" "$BLENDER_BASE_URL/Blender$BLENDER_SERIES/$name.tar.xz"
  fi
  echo "$BLENDER_LINUX_SHA256  $archive" | sha256sum --check --quiet
  tar -xf "$archive" -C "$dest"
fi
echo "$binary"
