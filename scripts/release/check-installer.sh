#!/usr/bin/env bash
# Checks a tester installer works on this machine (T-245 to T-248): installs or opens it
# into a throwaway folder, then starts the installed app headless for a few frames and
# requires the Rust extension to load with no errors. Linux runs it from a read-only
# copy, as the AppImage's mount is.
# Usage: scripts/release/check-installer.sh <platform> <installer>
set -euo pipefail
# shellcheck source=scripts/lib/installer.sh
. "$(dirname "$0")/../lib/installer.sh"

# Frames to run the app for, and the line godot-rust prints once the extension loaded.
APP_FRAMES=30
EXTENSION_LOADED="Initialize godot-rust"

platform="${1:?usage: $0 <platform> <installer>}"
installer="${2:?missing installer}"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-installer-check.XXXXXX")"
# Cleans up on exit: unmounts a disk image first (the mount sits inside the work folder
# and is read-only), then makes the Linux copy writable again and deletes everything.
cleanup() {
  if [ -n "${mount:-}" ]; then hdiutil detach -quiet "$mount" || true; fi
  chmod -R u+w "$work" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
chmod +x "$installer" 2>/dev/null || true

# 1. Install into the throwaway folder and find the payload (godot-app and project).
case "$platform" in
  linux)
    (cd "$work" && "$installer" --appimage-extract >/dev/null)
    payload="$work/squashfs-root/usr/share/$STB_APPIMAGE_PREFIX"
    [ -x "$work/squashfs-root/AppRun" ] || { echo "AppImage has no AppRun" >&2; exit 1; }
    ;;
  macos)
    mount="$work/mount"
    mkdir -p "$mount"
    hdiutil attach -quiet -nobrowse -readonly -mountpoint "$mount" "$installer"
    app="$mount/$STB_APP_DISPLAY_NAME.app"
    # The mount is read-only, like a user running it from the disk image.
    payload="$app/Contents/Resources"
    [ -x "$app/Contents/MacOS/launcher" ] || { echo "app has no launcher" >&2; exit 1; }
    ;;
  windows)
    # Git Bash would rewrite "/VERYSILENT" and "/DIR=" as paths; turn that off for this call.
    MSYS2_ARG_CONV_EXCL="*" "$installer" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="$(cygpath -w "$work/app")"
    payload="$work/app"
    ;;
  *) echo "no installer for platform: $platform" >&2; exit 1 ;;
esac
for item in VERSION README.txt project/project.godot LICENSES/godot-LICENSE.txt; do
  [ -e "$payload/$item" ] || { echo "installed app is missing $item" >&2; exit 1; }
done
# The version in the file must be the one in the installer's name.
grep -qF "$(cat "$payload/VERSION")" <<<"$(basename "$installer")" || {
  echo "installer name does not carry the version $(cat "$payload/VERSION")" >&2; exit 1; }
[ "$platform" = linux ] && chmod -R a-w "$work/squashfs-root"

# 2. Start the installed app headless; it must load the extension and print no errors.
log="$work/app.log"
"$payload/godot-app/$(godot_pin "$platform" BIN)" --headless --path "$payload/project" \
  --quit-after "$APP_FRAMES" >"$log" 2>&1 || { cat "$log"; exit 1; }
if ! grep -q "$EXTENSION_LOADED" "$log" || grep -qE "ERROR|SCRIPT ERROR" "$log"; then
  echo "the installed app did not start cleanly:" >&2
  cat "$log" >&2
  exit 1
fi
echo "installer OK: $(basename "$installer")"
