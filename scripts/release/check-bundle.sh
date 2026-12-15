#!/usr/bin/env bash
# Checks a packaged release download works on this machine before it is published
# (T-008): unpacks it, exports the oval with its stb-export, validates that with its
# stb-validate, and starts its Godot app headless for a few frames, requiring the
# Rust extension to load and no engine or script errors.
# Usage: scripts/release/check-bundle.sh <platform> <archive>
set -euo pipefail
# shellcheck source=scripts/lib/release.sh
. "$(dirname "$0")/../lib/release.sh"

# Frames to run the app for: enough to build the editor screen and draw it once.
APP_FRAMES=30
# Godot-rust prints this line once the extension has loaded.
EXTENSION_LOADED="Initialize godot-rust"
# Track id for the test export (AC rule: a-z, 0-9 and _).
CHECK_TRACK_ID=release_check

platform="${1:?usage: $0 <platform> <archive>}"
archive="${2:?missing archive}"
exe="$(exe_suffix "$platform")"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-bundle-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# 1. Unpack (7-Zip or unzip for zip files, tar otherwise) and find the bundle folder.
case "$archive" in
  *.zip)
    if command -v 7z >/dev/null 2>&1; then 7z x -y "$archive" -o"$work" >/dev/null
    else unzip -q "$archive" -d "$work"; fi
    ;;
  *) tar -xzf "$archive" -C "$work" ;;
esac
bundle="$(find "$work" -mindepth 1 -maxdepth 1 -type d | head -n 1)"
for item in README.txt VERSION LICENSES/godot-LICENSE.txt project/project.godot; do
  [ -e "$bundle/$item" ] || { echo "bundle is missing $item" >&2; exit 1; }
done

# 2. The bundled tools export a track and pass their own validator.
"$bundle/tools/stb-export$exe" oval --out "$work/tracks" --id "$CHECK_TRACK_ID"
"$bundle/tools/stb-validate$exe" "$work/tracks/$CHECK_TRACK_ID"

# 3. The bundled app starts with its extension and reports no errors.
log="$work/app.log"
"$bundle/godot-app/$(godot_pin "$platform" BIN)" --headless --path "$bundle/project" \
  --quit-after "$APP_FRAMES" >"$log" 2>&1 || { cat "$log"; exit 1; }
if ! grep -q "$EXTENSION_LOADED" "$log" || grep -qE "ERROR|SCRIPT ERROR" "$log"; then
  echo "the bundled app did not start cleanly:" >&2
  cat "$log" >&2
  exit 1
fi
echo "bundle OK: $(basename "$archive")"
