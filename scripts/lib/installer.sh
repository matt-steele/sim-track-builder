#!/usr/bin/env bash
# Helpers for turning a release bundle into a tester installer (T-245 to T-248): a
# Windows setup .exe (Inno Setup), a macOS .dmg holding a .app, and a Linux AppImage.
# Source this file; it defines functions only and changes no shell options. Every
# function has a test in scripts/tests/test-installer-lib.sh. All installers are
# UNSIGNED unless a signing hook is set (see sign_artifact and docs/RELEASING.md).

# shellcheck source=scripts/lib/release.sh
. "$(dirname "${BASH_SOURCE[0]}")/release.sh"

# Where the installer templates live.
STB_INSTALLER_DIR="$STB_ROOT/scripts/release/installer"
# Folder name the app is installed under inside an AppImage (usr/share/<this>).
STB_APPIMAGE_PREFIX="$STB_ARCHIVE_PREFIX"
# Reverse-DNS id of the macOS app (CFBundleIdentifier).
STB_MACOS_BUNDLE_ID="app.simtrackbuilder.editor"
# Stable id Windows uses to recognise this app across versions (Inno Setup AppId).
STB_WINDOWS_APP_GUID="6B0F4E53-8A52-4C0B-9C63-5D1B2E7A9F10"
# Publisher shown in Windows' installed-apps list.
STB_PUBLISHER="Matt Steele"
# macOS code-signing identity; "-" is an ad-hoc signature (no account needed), which
# Apple Silicon needs before it will run the app at all. Set a Developer ID to sign.
STB_MACOS_SIGN_IDENTITY="${STB_MACOS_SIGN_IDENTITY:--}"

# Prints the installer's file name for a platform.
# Usage: installer_name <version> <platform>
installer_name() {
  local version="$1" platform="$2"
  case "$platform" in
    windows) echo "${STB_ARCHIVE_PREFIX}-${version}-windows-setup.exe" ;;
    macos) echo "${STB_ARCHIVE_PREFIX}-${version}-macos.dmg" ;;
    linux) echo "${STB_ARCHIVE_PREFIX}-${version}-linux-x86_64.AppImage" ;;
    *)
      echo "no installer for platform: $platform" >&2
      return 1
      ;;
  esac
}

# Prints the plain x.y.z part of a version, for fields that allow only numbers:
# "0.2.0" and "0.2.0-dev.abc1234" both give "0.2.0".
# Usage: numeric_version <version>
numeric_version() {
  echo "${1%%-*}"
}

# Prints the four-part form Windows version info needs ("0.2.0" -> "0.2.0.0").
# Usage: numeric_version_4 <version>
numeric_version_4() {
  echo "$(numeric_version "$1").0"
}

# Fills a template: every @KEY@ becomes the VALUE of a KEY=VALUE argument.
# Usage: render_template <template> <out_file> KEY=VALUE...
render_template() {
  local template="$1" out="$2" pair key value
  shift 2
  [ -f "$template" ] || { echo "no template $template" >&2; return 1; }
  cp "$template" "$out"
  for pair in "$@"; do
    key="${pair%%=*}"
    value="${pair#*=}"
    # Escape the characters sed treats specially in a replacement (\ & and the | delimiter).
    value="$(printf '%s' "$value" | sed -e 's/[\\&|]/\\&/g')"
    sed -e "s|@${key}@|${value}|g" "$out" >"$out.tmp" && mv "$out.tmp" "$out"
  done
  # Anything left unfilled would ship as literal text, so fail instead.
  if grep -qE '@[A-Z_]+@' "$out"; then
    echo "unfilled placeholder in $out: $(grep -oE '@[A-Z_]+@' "$out" | sort -u | tr '\n' ' ')" >&2
    return 1
  fi
}

# Unpacks a release archive into a folder and prints the bundle folder inside it.
# Usage: unpack_bundle <archive> <dest_dir>
unpack_bundle() {
  local archive="$1" dest="$2"
  mkdir -p "$dest"
  case "$archive" in
    *.zip)
      if command -v 7z >/dev/null 2>&1; then 7z x -y "$archive" -o"$dest" >/dev/null || return 1
      else unzip -q "$archive" -d "$dest" || return 1; fi
      ;;
    *) tar -xzf "$archive" -C "$dest" || return 1 ;;
  esac
  find "$dest" -mindepth 1 -maxdepth 1 -type d | head -n 1
}

# Copies the parts of a bundle the installed app needs into a folder.
# Usage: copy_payload <bundle_dir> <dest_dir>
copy_payload() {
  local bundle="$1" dest="$2" item
  mkdir -p "$dest"
  for item in godot-app project tools LICENSES README.txt VERSION; do
    [ -e "$bundle/$item" ] || { echo "bundle is missing $item" >&2; return 1; }
    cp -R "$bundle/$item" "$dest/"
  done
}

# Lays out a Linux AppDir (what appimagetool packs): the payload under usr/share, an
# AppRun starter, a desktop entry and an icon.
# Usage: stage_appdir <bundle_dir> <appdir> <version>
stage_appdir() {
  local bundle="$1" appdir="$2" version="$3" bin
  bin="$(basename "$(godot_pin linux BIN)")"
  rm -rf "$appdir"
  copy_payload "$bundle" "$appdir/usr/share/$STB_APPIMAGE_PREFIX" || return 1
  render_template "$STB_INSTALLER_DIR/AppRun.in" "$appdir/AppRun" \
    "PREFIX=$STB_APPIMAGE_PREFIX" "GODOT_BIN=$bin" || return 1
  chmod +x "$appdir/AppRun"
  render_template "$STB_INSTALLER_DIR/stb.desktop.in" "$appdir/$STB_APPIMAGE_PREFIX.desktop" \
    "NAME=$STB_APP_DISPLAY_NAME" "PREFIX=$STB_APPIMAGE_PREFIX" "VERSION=$version" || return 1
  cp "$STB_INSTALLER_DIR/icon-512.png" "$appdir/$STB_APPIMAGE_PREFIX.png"
}

# Lays out "Sim Track Builder.app": Info.plist, a launcher, and the payload in Resources.
# Usage: stage_macos_app <bundle_dir> <app_dir> <version>
stage_macos_app() {
  local bundle="$1" app="$2" version="$3" bin
  bin="$(godot_pin macos BIN)"
  rm -rf "$app"
  mkdir -p "$app/Contents/MacOS"
  copy_payload "$bundle" "$app/Contents/Resources" || return 1
  render_template "$STB_INSTALLER_DIR/macos-launcher.in" "$app/Contents/MacOS/launcher" \
    "GODOT_BIN=$bin" || return 1
  chmod +x "$app/Contents/MacOS/launcher"
  cp "$STB_INSTALLER_DIR/icon.icns" "$app/Contents/Resources/icon.icns"
  render_template "$STB_INSTALLER_DIR/macos-Info.plist.in" "$app/Contents/Info.plist" \
    "NAME=$STB_APP_DISPLAY_NAME" "BUNDLE_ID=$STB_MACOS_BUNDLE_ID" "VERSION=$version" \
    "NUMERIC_VERSION=$(numeric_version "$version")"
}

# Prints the Inno Setup script for a Windows bundle, filled in.
# The icon path defaults to the repository's; the caller passes it in Windows form on Windows.
# Usage: render_windows_script <bundle_dir> <out_dir> <version> <script_path> [icon_path]
render_windows_script() {
  local bundle="$1" out_dir="$2" version="$3" script="$4" icon="${5:-$STB_INSTALLER_DIR/icon.ico}" exe
  # Shortcuts start the windowed Godot, not the console build the checks use.
  exe="$(basename "$(godot_pin windows BIN)")"
  exe="${exe/_console/}"
  render_template "$STB_INSTALLER_DIR/windows.iss.in" "$script" \
    "NAME=$STB_APP_DISPLAY_NAME" "VERSION=$version" "NUMERIC_VERSION=$(numeric_version_4 "$version")" \
    "PUBLISHER=$STB_PUBLISHER" "APP_GUID=$STB_WINDOWS_APP_GUID" "GODOT_EXE=$exe" \
    "BUNDLE_DIR=$bundle" "OUT_DIR=$out_dir" "ICON=$icon" \
    "OUTPUT_BASE=$(basename "$(installer_name "$version" windows)" .exe)"
}

# Runs the signing hook for a platform on a finished file, if one is configured:
# STB_SIGN_WINDOWS_CMD, STB_SIGN_MACOS_CMD (for example notarisation) or
# STB_SIGN_LINUX_CMD is run with the file's path as its only argument. With none set the
# file stays unsigned, which is what every tester build is today.
# Usage: sign_artifact <platform> <file>
sign_artifact() {
  local platform="$1" file="$2" var cmd
  var="STB_SIGN_$(printf '%s' "$platform" | tr '[:lower:]' '[:upper:]')_CMD"
  cmd="${!var-}"
  if [ -z "$cmd" ]; then
    echo "unsigned: $(basename "$file") (no $var set)"
    return 0
  fi
  # The command comes from the workflow's own environment, never from a PR or tag name.
  # shellcheck disable=SC2086 # Word splitting is how a command and its flags are given.
  $cmd "$file"
}

# Prints each required platform whose installer is missing from a folder.
# Usage: missing_installers <dir> <version>
missing_installers() {
  local dir="$1" version="$2" platform
  for platform in $STB_REQUIRED_PLATFORMS; do
    [ -f "$dir/$(installer_name "$version" "$platform")" ] || echo "$platform"
  done
}

# Downloads the pinned appimagetool, checks its checksum and makes it runnable.
# Usage: fetch_appimagetool <dest_file>
fetch_appimagetool() {
  local dest="$1"
  fetch_verified "$(pin APPIMAGETOOL_URL)" 256 "$(pin APPIMAGETOOL_SHA256)" "$dest" || return 1
  chmod +x "$dest"
}

# Downloads the pinned AppImage runtime and checks its checksum.
# Usage: fetch_appimage_runtime <dest_file>
fetch_appimage_runtime() {
  fetch_verified "$(pin APPIMAGE_RUNTIME_URL)" 256 "$(pin APPIMAGE_RUNTIME_SHA256)" "$1"
}
