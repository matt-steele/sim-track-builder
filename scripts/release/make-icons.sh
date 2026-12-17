#!/usr/bin/env bash
# Rebuilds the installer icons from the 1024-pixel master icon.png (T-245): icon-512.png
# for the AppImage, icon.ico for Windows (16 to 256 px) and icon.icns for macOS (16 to 1024 px).
# To change the icon, edit icon.svg, export it to icon.png at 1024x1024 with a transparent
# background, run this script and commit the results. Needs ImageMagick (convert) and python3.
# Usage: scripts/release/make-icons.sh
set -euo pipefail

dir="$(cd "$(dirname "$0")/installer" && pwd)"
# Pixel sizes inside the Windows icon, and the macOS icon types as "type:size" pairs.
ICO_SIZES="16,24,32,48,64,128,256"
ICNS_TYPES="icp4:16 icp5:32 icp6:64 ic07:128 ic08:256 ic09:512 ic10:1024"
LINUX_SIZE=512

# 1. Linux PNG and the Windows icon.
convert "$dir/icon.png" -resize "${LINUX_SIZE}x${LINUX_SIZE}" "$dir/icon-512.png"
convert "$dir/icon.png" -define "icon:auto-resize=$ICO_SIZES" "$dir/icon.ico"

# 2. The macOS icon: a short header, then each size as a PNG chunk tagged with its type.
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-icons.XXXXXX")"
trap 'rm -rf "$work"' EXIT
for pair in $ICNS_TYPES; do
  convert "$dir/icon.png" -resize "${pair#*:}x${pair#*:}" "$work/${pair%%:*}.png"
done
# shellcheck disable=SC2086 # the type list is split into arguments on purpose.
python3 - "$work" "$dir/icon.icns" $ICNS_TYPES <<'PY'
import struct, sys
work, out, pairs = sys.argv[1], sys.argv[2], sys.argv[3:]
chunks = b""
for pair in pairs:
    kind = pair.split(":")[0]
    data = open(f"{work}/{kind}.png", "rb").read()
    chunks += kind.encode() + struct.pack(">I", len(data) + 8) + data
open(out, "wb").write(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)
PY
echo "icons rebuilt in $dir"
