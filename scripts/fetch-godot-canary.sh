#!/usr/bin/env bash
# Downloads a Godot beta or release candidate for the canary job (STBG-20), checks it against
# the SHA-512 its own release lists, unpacks it and prints the binary's path.
# Usage: scripts/fetch-godot-canary.sh <canary tag> [platform] [dest_dir]
#   canary tag: for example 4.9-beta1 (scripts/godot-canary-tag.sh finds the newest)
# File names follow the pinned runtime release (scripts/godot/pins.env) with the version swapped.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/release.sh
. "$here/lib/release.sh"
# shellcheck source=scripts/lib/canary.sh
. "$here/lib/canary.sh"

tag="${1:?usage: $0 <canary tag> [platform] [dest_dir]}"
platform="${2:-$(host_platform)}"
dest="${3:-godot-canary}"
canary_check_tag "$tag"
pinned="$(pin GODOT_RUNTIME_VERSION)"
base="$(pin GODOT_RUNTIME_DOWNLOAD_BASE)/$tag"
zip_name="$(canary_name "$(godot_pin "$platform" ZIP GODOT_RUNTIME)" "$pinned" "$tag")"
bin="$dest/$(canary_name "$(godot_pin "$platform" BIN GODOT_RUNTIME)" "$pinned" "$tag")"

# Fetch the release's own checksum list, then the zip, verified against it.
work="$(mktemp -d "${TMPDIR:-/tmp}/godot-canary.XXXXXX")"
trap 'rm -rf "$work"' EXIT
curl -fsSL --retry 3 -o "$work/sums" "$base/$STB_CANARY_SUMS_FILE"
fetch_verified "$base/$zip_name" 512 "$(canary_sum "$work/sums" "$zip_name")" "$work/godot.zip"

# Unpack with unzip where it exists; Windows runners have 7-Zip instead.
mkdir -p "$dest"
if command -v unzip >/dev/null 2>&1; then
  unzip -q -o "$work/godot.zip" -d "$dest"
else
  7z x -y "$work/godot.zip" -o"$dest" >/dev/null
fi
chmod +x "$bin" 2>/dev/null || true
[ -e "$bin" ] || { echo "Godot binary not found at $bin" >&2; exit 1; }
echo "$bin"
