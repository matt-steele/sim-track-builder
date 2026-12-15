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
# Usage: godot_pin <platform> <ZIP|SHA512|BIN>
godot_pin() {
  local platform="$1" field="$2"
  # Upper-case the platform to build the key, e.g. linux + ZIP -> GODOT_LINUX_ZIP.
  pin "GODOT_$(printf '%s' "$platform" | tr '[:lower:]' '[:upper:]')_${field}"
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
