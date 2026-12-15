#!/usr/bin/env bash
# Downloads the pinned Godot release for a platform, checks its SHA-512 and unpacks it.
# Prints the path of the Godot binary to run, so CI can capture it:
#   bin="$(scripts/fetch-godot.sh linux godot-app)"
# Usage: scripts/fetch-godot.sh [platform] [dest_dir]
#   platform: linux, windows or macos (defaults to this machine's)
#   dest_dir: where to unpack (default: godot-app)
# Pins (version, file names, checksums) are in scripts/godot/pins.env.
set -euo pipefail
# shellcheck source=scripts/lib/release.sh
. "$(dirname "$0")/lib/release.sh"

platform="${1:-$(host_platform)}"
dest="${2:-godot-app}"
zip_name="$(godot_pin "$platform" ZIP)"
bin="$dest/$(godot_pin "$platform" BIN)"

# Download into a temporary file that is always cleaned up, then verify it.
zip_file="$(mktemp "${TMPDIR:-/tmp}/godot.XXXXXX")"
trap 'rm -f "$zip_file"' EXIT
fetch_verified "$(pin GODOT_DOWNLOAD_BASE)/$(pin GODOT_VERSION)/$zip_name" \
  512 "$(godot_pin "$platform" SHA512)" "$zip_file"

# Unpack with unzip where it exists; Windows runners have 7-Zip instead.
mkdir -p "$dest"
if command -v unzip >/dev/null 2>&1; then
  unzip -q -o "$zip_file" -d "$dest"
else
  7z x -y "$zip_file" -o"$dest" >/dev/null
fi
chmod +x "$bin" 2>/dev/null || true
[ -e "$bin" ] || { echo "Godot binary not found at $bin" >&2; exit 1; }
echo "$bin"
