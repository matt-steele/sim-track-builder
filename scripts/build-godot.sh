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
# Copy whichever library this platform produced. The old copy is removed first:
# on macOS, overwriting a signed library in place leaves a stale cached code
# signature, and the kernel then kills Godot when it loads it (exit 137, no output).
for lib in libstb_godot.so stb_godot.dll libstb_godot.dylib; do
  if [ -f "$root/target/$profile/$lib" ]; then
    rm -f "$root/godot/bin/$lib"
    cp "$root/target/$profile/$lib" "$root/godot/bin/"
  fi
done
# Register the extension so Godot loads it without first opening the project in the editor
# (the editor's import step currently aborts on exit with this extension; see crates/README.md).
mkdir -p "$root/godot/.godot"
echo "res://stb.gdextension" > "$root/godot/.godot/extension_list.cfg"
echo "Extension copied to godot/bin"
