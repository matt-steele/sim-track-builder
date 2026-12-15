#!/usr/bin/env bash
# Builds the Rust extension and copies it where godot/stb.gdextension expects it.
# Usage: scripts/build-godot.sh [debug|release]   (default: release)
set -euo pipefail
profile="${1:-release}"
root="$(cd "$(dirname "$0")/.." && pwd)"
flag=""
[ "$profile" = "release" ] && flag="--release"
cargo build -p stb-godot $flag --manifest-path "$root/Cargo.toml"
mkdir -p "$root/godot/bin"
# Copy whichever library this platform produced.
for lib in libstb_godot.so stb_godot.dll libstb_godot.dylib; do
  [ -f "$root/target/$profile/$lib" ] && cp "$root/target/$profile/$lib" "$root/godot/bin/"
done
# Register the extension so Godot loads it without first opening the project in the editor
# (the editor's import step currently aborts on exit with this extension; see crates/README.md).
mkdir -p "$root/godot/.godot"
echo "res://stb.gdextension" > "$root/godot/.godot/extension_list.cfg"
# Bundle the starter layouts so the app's preset menu can offer them.
mkdir -p "$root/godot/presets"
cp "$root"/presets/tracks/*.stbtrack "$root/godot/presets/"
echo "Extension copied to godot/bin, presets to godot/presets"
