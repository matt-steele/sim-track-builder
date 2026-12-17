#!/usr/bin/env bash
# Builds one platform's tester installer from its release archive (T-245 to T-248) and
# prints the installer's path. Installers are UNSIGNED unless a signing hook is set
# (sign_artifact in scripts/lib/installer.sh, docs/RELEASING.md).
#   windows -> sim-track-builder-<version>-windows-setup.exe   (Inno Setup; needs iscc)
#   macos   -> sim-track-builder-<version>-macos.dmg           (needs hdiutil, so a Mac)
#   linux   -> sim-track-builder-<version>-linux-x86_64.AppImage
# Usage: scripts/release/make-installer.sh <platform> <version> <archive> <out_dir>
set -euo pipefail
# shellcheck source=scripts/lib/installer.sh
. "$(dirname "$0")/../lib/installer.sh"

platform="${1:?usage: $0 <platform> <version> <archive> <out_dir>}"
version="${2:?missing version}"
archive="${3:?missing release archive}"
out_dir="${4:?missing output folder}"
# Where Inno Setup 6 installs itself when it is not on PATH.
STB_INNO_SETUP_DEFAULT="/c/Program Files (x86)/Inno Setup 6/ISCC.exe"
mkdir -p "$out_dir"
out_dir="$(cd "$out_dir" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-installer.XXXXXX")"
trap 'rm -rf "$work"' EXIT
installer="$out_dir/$(installer_name "$version" "$platform")"
bundle="$(unpack_bundle "$archive" "$work/unpacked")"
rm -f "$installer"

case "$platform" in
  linux)
    # 1. Lay out the AppDir, then pack it. --appimage-extract-and-run works where FUSE is missing.
    stage_appdir "$bundle" "$work/AppDir" "$version"
    fetch_appimagetool "$work/appimagetool"
    fetch_appimage_runtime "$work/runtime"
    ARCH=x86_64 "$work/appimagetool" --appimage-extract-and-run --no-appstream \
      --runtime-file "$work/runtime" \
      "$work/AppDir" "$installer" >/dev/null
    ;;
  macos)
    # 1. Build the .app, sign it ad hoc (or with a configured identity) so Apple Silicon runs it.
    stage_macos_app "$bundle" "$work/dmg/$STB_APP_DISPLAY_NAME.app" "$version"
    codesign --force --deep --sign "$STB_MACOS_SIGN_IDENTITY" "$work/dmg/$STB_APP_DISPLAY_NAME.app"
    # 2. The disk image shows the app, an Applications shortcut to drag it onto, and the README.
    ln -s /Applications "$work/dmg/Applications"
    cp "$bundle/README.txt" "$work/dmg/README.txt"
    hdiutil create -quiet -volname "$STB_APP_DISPLAY_NAME $version" -srcfolder "$work/dmg" \
      -format UDZO "$installer"
    ;;
  windows)
    # 1. Fill in the Inno Setup script and compile it. Paths are given in Windows form.
    script="$work/setup.iss"
    render_windows_script "$(cygpath -w "$bundle")" "$(cygpath -w "$out_dir")" "$version" "$script" \
      "$(cygpath -w "$STB_INSTALLER_DIR/icon.ico")"
    # GitHub's Windows runners may not have Inno Setup on PATH; use its default folder.
    iscc="$(command -v iscc || echo "$STB_INNO_SETUP_DEFAULT")"
    # Git Bash would rewrite "/Q" as a path; MSYS2_ARG_CONV_EXCL turns that off for this call.
    MSYS2_ARG_CONV_EXCL="*" "$iscc" /Q "$(cygpath -w "$script")"
    ;;
  *)
    echo "no installer for platform: $platform" >&2
    exit 1
    ;;
esac

# 2. Run the signing hook, if any, then report where the installer is.
sign_artifact "$platform" "$installer" >&2
echo "$installer"
