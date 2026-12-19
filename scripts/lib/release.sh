#!/usr/bin/env bash
# Shared helpers for fetching Godot and packaging release bundles (T-008, NFR-7).
# Source this file; it defines functions only and changes no shell options, so it
# is safe to source from scripts that use `set -euo pipefail` and from the tests in
# scripts/tests/test-release-lib.sh (every function here has a test there).
#
# Pinned values (Godot version, file names, checksums) live in scripts/godot/pins.env.

# Repository root, worked out from this file's location so callers can run from anywhere.
STB_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# The pins file every helper reads. Tests point this at a fixture.
STB_PINS_FILE="${STB_PINS_FILE:-$STB_ROOT/scripts/godot/pins.env}"
# Archive name prefix for release downloads.
STB_ARCHIVE_PREFIX="sim-track-builder"
# Name macOS shows in the menu bar, the Dock and the About box (the app bundle's
# CFBundleName). Keep in step with application/config/name in godot/project.godot.
STB_APP_DISPLAY_NAME="Sim Track Builder"

# Prints the platform name (linux, windows or macos) for a `uname -s` value.
# Usage: host_platform [uname_s]   (defaults to this machine's `uname -s`)
host_platform() {
  local kernel="${1:-$(uname -s)}"
  case "$kernel" in
    Linux) echo linux ;;
    Darwin) echo macos ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT) echo windows ;;
    *)
      echo "unsupported platform: $kernel" >&2
      return 1
      ;;
  esac
}

# Prints one pinned value from the pins file, failing if it is missing.
# Usage: pin <KEY>   e.g. pin GODOT_VERSION
pin() {
  local key="$1" value
  # Read the file in a subshell so its variables never leak into the caller.
  value="$(
    # shellcheck source=/dev/null
    . "$STB_PINS_FILE" && printf '%s' "${!key-}"
  )" || return 1
  if [ -z "$value" ]; then
    echo "missing pin $key in $STB_PINS_FILE" >&2
    return 1
  fi
  printf '%s\n' "$value"
}

# Prints a per-platform Godot pin, such as the zip name or binary path.
# Usage: godot_pin <platform> <ZIP|SHA512|BIN> [prefix]
#   prefix: GODOT (the one pinned release, default)
godot_pin() {
  local platform="$1" field="$2" prefix="${3:-GODOT}"
  # Upper-case the platform to build the key, e.g. linux + ZIP -> GODOT_LINUX_ZIP.
  pin "${prefix}_$(printf '%s' "$platform" | tr '[:lower:]' '[:upper:]')_${field}"
}

# Prints the pin-key prefix for a Godot track: "editor" (default) or "runtime".
# Usage: godot_track_prefix [editor|runtime]
godot_track_prefix() {
  case "${1:-editor}" in
    editor) echo GODOT ;;
    runtime) echo GODOT ;; # the runtime add-on shares the editor's Godot since 4.8
    *)
      echo "unknown Godot track '$1' (editor or runtime)" >&2
      return 1
      ;;
  esac
}

# Prints the checksum command for a SHA size: sha256sum/sha512sum where they exist
# (Linux, Git Bash on Windows), otherwise macOS's `shasum -a N`.
# Usage: sha_command <256|512>
sha_command() {
  local bits="$1"
  if command -v "sha${bits}sum" >/dev/null 2>&1; then
    echo "sha${bits}sum"
  else
    echo "shasum -a ${bits}"
  fi
}

# Downloads a URL to a file and checks its checksum, deleting the file if it is wrong.
# Usage: fetch_verified <url> <256|512> <expected_hex> <dest_file>
fetch_verified() {
  local url="$1" bits="$2" expected="$3" dest="$4" tool
  curl -fsSL --retry 3 -o "$dest" "$url" || return 1
  tool="$(sha_command "$bits")"
  # The tool prints "<sum>  <file>"; compare only the sum so paths never matter.
  if [ "$($tool "$dest" | cut -d' ' -f1)" != "$expected" ]; then
    echo "checksum mismatch for $url" >&2
    rm -f "$dest"
    return 1
  fi
}

# Prints the version from Cargo.toml's [workspace.package] section.
# Usage: workspace_version [cargo_toml]   (defaults to the repository's)
workspace_version() {
  local file="${1:-$STB_ROOT/Cargo.toml}"
  # Track the current [section]; print the first version = "x" inside [workspace.package].
  awk '
    /^\[/ { section = $0 }
    section == "[workspace.package]" && $1 == "version" {
      gsub(/"/, "", $3); print $3; found = 1; exit
    }
    END { if (!found) exit 1 }
  ' "$file"
}

# Prints the version a build is labelled with. A v-prefixed tag must match the
# workspace version (so a tag can never ship mislabelled binaries); any other build
# is "<workspace>-dev.<short sha>".
# Usage: release_version <tag_or_empty> <workspace_version> <commit_sha>
release_version() {
  local tag="$1" workspace="$2" sha="$3"
  if [ -z "$tag" ]; then
    echo "${workspace}-dev.${sha:0:7}"
    return 0
  fi
  if [ "$tag" != "v${workspace}" ]; then
    echo "tag $tag does not match the workspace version $workspace (expected v$workspace)" >&2
    return 1
  fi
  echo "$workspace"
}

# Prints the archive extension for a platform: zip on Windows, tar.gz elsewhere
# (tar keeps the executable bits that run.sh and the Godot binary need).
# Usage: archive_ext <platform>
archive_ext() {
  if [ "$1" = windows ]; then echo zip; else echo tar.gz; fi
}

# Prints the release archive's file name.
# Usage: archive_name <version> <platform>
archive_name() {
  echo "${STB_ARCHIVE_PREFIX}-$1-$2.$(archive_ext "$2")"
}

# Prints the executable suffix for a platform (".exe" on Windows, else nothing).
# Usage: exe_suffix <platform>
exe_suffix() {
  if [ "$1" = windows ]; then echo .exe; else echo ""; fi
}

# Platforms every release must include. macOS bundles are built and attached when
# they succeed, but are test builds (unsigned; see rust.yml), so they never block one.
STB_REQUIRED_PLATFORMS="linux windows"
# Godot project folders that are for development only and stay out of a bundle.
STB_PROJECT_DEV_DIRS="tests visual"
# The one file kept from the project's .godot cache: it registers the Rust extension.
STB_EXTENSION_LIST=".godot/extension_list.cfg"
# Name of the checksum file attached to a release.
STB_CHECKSUM_FILE="SHA256SUMS.txt"

# Folders of blender_plus/ a bundle leaves out: its tests, docs, process log and sample exports.
STB_PLUS_SKIP_DIRS="tests docs log contract/fixtures .pytest_cache .mypy_cache .ruff_cache .blender .cache"

# Copies the Track Polish code (blender_plus/) for a bundle, so the app's polished export finds
# the Blender build script next to the project folder.
# Usage: copy_blender_plus <blender_plus_dir> <dest_dir>
copy_blender_plus() {
  local src="$1" dest="$2" dir
  [ -f "$src/scripts/blender/build_blend.py" ] || { echo "no blender_plus in $src" >&2; return 1; }
  mkdir -p "$dest"
  cp -R "$src/." "$dest/"
  for dir in $STB_PLUS_SKIP_DIRS; do
    rm -rf "${dest:?}/$dir"
  done
}

# Copies the Godot project for a bundle, leaving out tests, visual checks and the
# editor cache (except the extension list, which Godot needs to load the extension).
# Usage: copy_project <godot_project_dir> <dest_dir>
copy_project() {
  local src="$1" dest="$2" dir
  [ -f "$src/project.godot" ] || { echo "no Godot project in $src" >&2; return 1; }
  mkdir -p "$dest"
  cp -R "$src/." "$dest/"
  for dir in $STB_PROJECT_DEV_DIRS; do
    rm -rf "${dest:?}/$dir"
  done
  # Rebuild .godot with only the extension list (if the source has one).
  rm -rf "${dest:?}/.godot"
  if [ -f "$src/$STB_EXTENSION_LIST" ]; then
    mkdir -p "$dest/.godot"
    cp "$src/$STB_EXTENSION_LIST" "$dest/$STB_EXTENSION_LIST"
  fi
}

# Archives one folder (by name, inside a parent folder) for a platform: zip on
# Windows (7-Zip on the runner, else zip), tar.gz elsewhere. Prints the archive path.
# Usage: make_archive <platform> <parent_dir> <folder_name> <archive_path>
make_archive() {
  local platform="$1" parent="$2" name="$3" archive="$4" abs
  # Resolve the archive path first, since the archivers run inside the parent folder.
  abs="$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")"
  rm -f "$abs"
  if [ "$(archive_ext "$platform")" = zip ]; then
    if command -v 7z >/dev/null 2>&1; then
      (cd "$parent" && 7z a -tzip "$abs" "$name" >/dev/null) || return 1
    else
      (cd "$parent" && zip -qr "$abs" "$name") || return 1
    fi
  else
    tar -czf "$abs" -C "$parent" "$name" || return 1
  fi
  echo "$abs"
}

# Prints each required platform whose archive is missing from a folder (nothing
# if all are there), so the publish step can refuse an incomplete release.
# Usage: missing_platforms <dir> <version>
missing_platforms() {
  local dir="$1" version="$2" platform
  for platform in $STB_REQUIRED_PLATFORMS; do
    [ -f "$dir/$(archive_name "$version" "$platform")" ] || echo "$platform"
  done
}

# Writes SHA256SUMS.txt in a folder for every release archive in it, in the
# "<sum>  <file>" form that `sha256sum -c` reads. Prints the checksum file's path.
# Usage: write_checksums <dir>
write_checksums() {
  local dir="$1" tool
  tool="$(sha_command 256)"
  # Hash from inside the folder so the file lists bare names, sorted for stable output.
  (
    cd "$dir" || exit 1
    # shellcheck disable=SC2012 # archive names are ours: no spaces or newlines.
    files="$(ls "$STB_ARCHIVE_PREFIX"-* 2>/dev/null | sort)"
    [ -n "$files" ] || { echo "no release archives in $dir" >&2; exit 1; }
    # shellcheck disable=SC2086 # split the names into arguments on purpose.
    $tool $files >"$STB_CHECKSUM_FILE"
  ) || return 1
  echo "$dir/$STB_CHECKSUM_FILE"
}

# Renames a macOS Godot app bundle as far as macOS is concerned: sets CFBundleName and
# CFBundleDisplayName in its Info.plist so the menu bar shows the app's name, not
# "Godot". The folder and executable keep their names, so launchers are unaffected.
# Then re-signs ad hoc (when codesign exists, i.e. on a Mac) because editing the plist
# invalidates the signature. Needs a text (XML) Info.plist, as Godot's is.
# Usage: brand_macos_app <Godot.app dir> [display_name]
brand_macos_app() {
  local app="$1" name="${2:-$STB_APP_DISPLAY_NAME}" plist tmp
  plist="$app/Contents/Info.plist"
  [ -f "$plist" ] || { echo "no Info.plist in $app" >&2; return 1; }
  tmp="$(mktemp)" || return 1
  # Replace the <string> on the line after each name key; leave everything else as is.
  awk -v name="$name" '
    swap && /<string>.*<\/string>/ { sub(/<string>.*<\/string>/, "<string>" name "</string>"); swap = 0 }
    /<key>CFBundle(Display)?Name<\/key>/ { swap = 1; seen++ }
    { print }
    END { if (!seen) exit 3 }
  ' "$plist" >"$tmp" || { rm -f "$tmp"; echo "no CFBundleName in $plist" >&2; return 1; }
  cat "$tmp" >"$plist"
  rm -f "$tmp"
  if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$app" >/dev/null 2>&1 || true
  fi
}
