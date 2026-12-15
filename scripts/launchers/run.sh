#!/usr/bin/env bash
# Starts the Sim Track Builder app from this folder (Linux and macOS).
here="$(cd "$(dirname "$0")" && pwd)"
if [ -x "$here/godot-app/Godot.app/Contents/MacOS/Godot" ]; then
  exec "$here/godot-app/Godot.app/Contents/MacOS/Godot" --path "$here/project"
fi
exec "$here"/godot-app/Godot_v*_linux.x86_64 --path "$here/project"
