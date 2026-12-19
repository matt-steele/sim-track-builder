#!/usr/bin/env bash
# Packages one platform's release download (T-008, NFR-7): the Godot runtime, the app
# project with its Rust extension, the stb-export and stb-validate tools, a launcher,
# a README and the licences, in sim-track-builder-<version>-<platform>.<zip|tar.gz>.
# Prints the archive's path.
#
# Run from a checkout where these are already built:
#   scripts/build-godot.sh release                                    (extension in godot/bin)
#   cargo build --release -p stb-cli -p stb-validate                  (tools in target/release)
#   scripts/fetch-godot.sh <platform> <godot_dir>                     (Godot runtime)
# Usage: scripts/release/package.sh <platform> <version> <godot_dir> <out_dir>
set -euo pipefail
# shellcheck source=scripts/lib/release.sh
. "$(dirname "$0")/../lib/release.sh"

platform="${1:?usage: $0 <platform> <version> <godot_dir> <out_dir>}"
version="${2:?missing version}"
godot_dir="${3:?missing Godot folder}"
out_dir="${4:?missing output folder}"
exe="$(exe_suffix "$platform")"
archive="$(archive_name "$version" "$platform")"
# The bundle's top folder has the archive's name, so it unpacks into its own folder.
name="${archive%."$(archive_ext "$platform")"}"
stage="$out_dir/stage"
bundle="$stage/$name"

# Start from an empty staging folder so a rerun never mixes in old files.
rm -rf "$stage"
mkdir -p "$bundle/tools" "$bundle/LICENSES"

# 1. The app project (without tests) and the Godot runtime it runs on.
copy_project "$STB_ROOT/godot" "$bundle/project"
cp -R "$godot_dir/." "$bundle/godot-app/"
# On macOS the menu bar shows the bundle's name, so rename it from "Godot".
if [ "$platform" = macos ]; then
  brand_macos_app "$bundle/godot-app/Godot.app"
fi

# 1b. The Track Polish scripts the app's polished export runs in Blender.
copy_blender_plus "$STB_ROOT/blender_plus" "$bundle/blender_plus"

# 2. The command-line tools.
for tool in stb-export stb-validate; do
  cp "$STB_ROOT/target/release/$tool$exe" "$bundle/tools/"
done

# 3. The launcher for this platform (run.bat on Windows, run.sh elsewhere).
if [ "$platform" = windows ]; then
  cp "$STB_ROOT/scripts/launchers/run.bat" "$bundle/"
else
  cp "$STB_ROOT/scripts/launchers/run.sh" "$bundle/"
  chmod +x "$bundle/run.sh" "$bundle/tools/"*
fi

# 4. README with this build's details, and Godot's licence and notices (their own terms).
sed -e "s/@VERSION@/$version/" -e "s/@PLATFORM@/$platform/" -e "s/@GODOT@/$(pin GODOT_VERSION)/" \
  "$STB_ROOT/scripts/release/README.txt" >"$bundle/README.txt"
echo "$version" >"$bundle/VERSION"
notices="$(pin GODOT_NOTICES_BASE)"
fetch_verified "$notices/LICENSE.txt" 256 "$(pin GODOT_LICENSE_SHA256)" "$bundle/LICENSES/godot-LICENSE.txt"
fetch_verified "$notices/COPYRIGHT.txt" 256 "$(pin GODOT_COPYRIGHT_SHA256)" "$bundle/LICENSES/godot-COPYRIGHT.txt"
# Our own licence and the third-party notices the dependencies' licences require.
cp "$STB_ROOT/LICENSE" "$STB_ROOT/THIRD_PARTY_NOTICES.md" "$bundle/LICENSES/"

# 5. Archive it and drop the staging folder.
make_archive "$platform" "$stage" "$name" "$out_dir/$archive"
rm -rf "$stage"
