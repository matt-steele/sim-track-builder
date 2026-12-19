#!/usr/bin/env bash
# Unit tests for scripts/lib/release.sh: one test per function (NFR-10).
# Runs offline: downloads use file:// URLs and pins come from a fixture file.
# Usage: scripts/tests/test-release-lib.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-release-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# A pins fixture so the tests never depend on the real Godot version.
cat >"$work/pins.env" <<'PINS'
GODOT_VERSION=9.9.9-test
GODOT_LINUX_ZIP=godot-linux.zip
GODOT_MACOS_BIN=Godot.app/Contents/MacOS/Godot
GODOT_RUNTIME_LINUX_ZIP=godot-runtime-linux.zip
PINS
export STB_PINS_FILE="$work/pins.env"
# shellcheck source=scripts/lib/release.sh
. "$here/../lib/release.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}
# Reports a failure if the command that just ran succeeded when it should not have.
assert_fails() {
  if [ "$2" -eq 0 ]; then
    echo "FAIL $1: expected a failure"
    failures=$((failures + 1))
  fi
}

test_host_platform() {
  assert_eq "host_platform Linux" linux "$(host_platform Linux)"
  assert_eq "host_platform Darwin" macos "$(host_platform Darwin)"
  assert_eq "host_platform Git Bash" windows "$(host_platform MINGW64_NT-10.0)"
  host_platform Plan9 2>/dev/null
  assert_fails "host_platform unknown" $?
  # With no argument it must name this machine without failing.
  host_platform >/dev/null
  assert_eq "host_platform default" 0 $?
}

test_pin() {
  assert_eq "pin present" 9.9.9-test "$(pin GODOT_VERSION)"
  pin GODOT_NOT_THERE 2>/dev/null
  assert_fails "pin missing" $?
  # Reading pins must not leak them into this shell.
  assert_eq "pin no leak" "" "${GODOT_VERSION-}"
}

test_godot_pin() {
  assert_eq "godot_pin linux ZIP" godot-linux.zip "$(godot_pin linux ZIP)"
  assert_eq "godot_pin macos BIN" Godot.app/Contents/MacOS/Godot "$(godot_pin macos BIN)"
  assert_eq "godot_pin runtime prefix" godot-runtime-linux.zip "$(godot_pin linux ZIP GODOT_RUNTIME)"
  godot_pin windows ZIP 2>/dev/null
  assert_fails "godot_pin missing" $?
}

test_godot_track_prefix() {
  assert_eq "godot_track_prefix default" GODOT "$(godot_track_prefix)"
  assert_eq "godot_track_prefix editor" GODOT "$(godot_track_prefix editor)"
  assert_eq "godot_track_prefix runtime" GODOT_RUNTIME "$(godot_track_prefix runtime)"
  godot_track_prefix nonsense 2>/dev/null
  assert_fails "godot_track_prefix unknown" $?
}

test_sha_command() {
  # Either form works; check it really hashes.
  local tool sum
  tool="$(sha_command 256)"
  sum="$(printf 'abc' | $tool | cut -d' ' -f1)"
  assert_eq "sha_command 256" ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad "$sum"
}

test_fetch_verified() {
  local tool good
  printf 'payload' >"$work/source.bin"
  tool="$(sha_command 512)"
  good="$($tool "$work/source.bin" | cut -d' ' -f1)"
  fetch_verified "file://$work/source.bin" 512 "$good" "$work/ok.bin"
  assert_eq "fetch_verified good" payload "$(cat "$work/ok.bin")"
  fetch_verified "file://$work/source.bin" 512 deadbeef "$work/bad.bin" 2>/dev/null
  assert_fails "fetch_verified bad sum" $?
  assert_eq "fetch_verified removes bad file" no "$([ -e "$work/bad.bin" ] && echo yes || echo no)"
  fetch_verified "file://$work/missing.bin" 512 "$good" "$work/none.bin" 2>/dev/null
  assert_fails "fetch_verified missing url" $?
}

test_workspace_version() {
  printf '[package]\nversion = "9.0.0"\n[workspace.package]\nversion = "1.2.3"\n' >"$work/Cargo.toml"
  assert_eq "workspace_version fixture" 1.2.3 "$(workspace_version "$work/Cargo.toml")"
  printf '[package]\nversion = "9.0.0"\n' >"$work/NoWorkspace.toml"
  workspace_version "$work/NoWorkspace.toml" >/dev/null
  assert_fails "workspace_version missing" $?
  # The repository's own Cargo.toml must have one.
  [ -n "$(workspace_version)" ]
  assert_eq "workspace_version repo" 0 $?
}

test_release_version() {
  assert_eq "release_version tag" 1.2.3 "$(release_version v1.2.3 1.2.3 abcdef1234)"
  assert_eq "release_version dev" 1.2.3-dev.abcdef1 "$(release_version "" 1.2.3 abcdef1234)"
  release_version v1.2.4 1.2.3 abcdef1234 2>/dev/null
  assert_fails "release_version mismatch" $?
}

test_archive_ext() {
  assert_eq "archive_ext windows" zip "$(archive_ext windows)"
  assert_eq "archive_ext linux" tar.gz "$(archive_ext linux)"
  assert_eq "archive_ext macos" tar.gz "$(archive_ext macos)"
}

test_archive_name() {
  assert_eq "archive_name" sim-track-builder-1.2.3-windows.zip "$(archive_name 1.2.3 windows)"
  assert_eq "archive_name tar" sim-track-builder-1.2.3-linux.tar.gz "$(archive_name 1.2.3 linux)"
}

test_exe_suffix() {
  assert_eq "exe_suffix windows" .exe "$(exe_suffix windows)"
  assert_eq "exe_suffix linux" "" "$(exe_suffix linux)"
}

test_copy_project() {
  local src="$work/proj"
  mkdir -p "$src/ui" "$src/tests/unit" "$src/visual" "$src/.godot/imported" "$src/bin"
  touch "$src/project.godot" "$src/ui/a.gd" "$src/tests/unit/t.gd" "$src/visual/v.gd" \
    "$src/.godot/imported/x" "$src/bin/libstb_godot.so"
  echo "res://stb.gdextension" >"$src/.godot/extension_list.cfg"
  copy_project "$src" "$work/proj-out"
  local listing
  listing="$(cd "$work/proj-out" && find . -type f | sort | tr '\n' ' ')"
  assert_eq "copy_project files" "./.godot/extension_list.cfg ./bin/libstb_godot.so ./project.godot ./ui/a.gd " "$listing"
  copy_project "$work/not-a-project" "$work/none" 2>/dev/null
  assert_fails "copy_project no project" $?
}

test_copy_blender_plus() {
  local src="$work/plus"
  mkdir -p "$src/scripts/blender" "$src/src" "$src/tests" "$src/docs" "$src/contract/fixtures" "$src/contract/examples"
  touch "$src/scripts/blender/build_blend.py" "$src/src/a.py" "$src/tests/t.py" "$src/docs/d.md" \
    "$src/contract/fixtures/f.json" "$src/contract/examples/e.json"
  copy_blender_plus "$src" "$work/plus-out"
  local listing
  listing="$(cd "$work/plus-out" && find . -type f | sort | tr '\n' ' ')"
  assert_eq "copy_blender_plus files" "./contract/examples/e.json ./scripts/blender/build_blend.py ./src/a.py " "$listing"
  copy_blender_plus "$work/not-plus" "$work/none" 2>/dev/null
  assert_fails "copy_blender_plus no scripts" $?
}

test_make_archive() {
  mkdir -p "$work/arch/bundle-x"
  printf 'hi' >"$work/arch/bundle-x/file.txt"
  local out
  out="$(make_archive linux "$work/arch" bundle-x "$work/arch/out.tar.gz")"
  assert_eq "make_archive tar path" "$work/arch/out.tar.gz" "$out"
  assert_eq "make_archive tar contents" "bundle-x/file.txt" "$(tar -tzf "$out" | grep file.txt)"
  # Zip needs 7z or zip; skip quietly on machines with neither.
  if command -v 7z >/dev/null 2>&1 || command -v zip >/dev/null 2>&1; then
    out="$(make_archive windows "$work/arch" bundle-x "$work/arch/out.zip")"
    assert_eq "make_archive zip made" yes "$([ -s "$out" ] && echo yes || echo no)"
  fi
}

test_missing_platforms() {
  mkdir -p "$work/rel"
  touch "$work/rel/$(archive_name 1.0.0 linux)"
  assert_eq "missing_platforms one" windows "$(missing_platforms "$work/rel" 1.0.0)"
  touch "$work/rel/$(archive_name 1.0.0 windows)"
  assert_eq "missing_platforms none" "" "$(missing_platforms "$work/rel" 1.0.0)"
}

test_write_checksums() {
  mkdir -p "$work/sums"
  printf 'abc' >"$work/sums/$STB_ARCHIVE_PREFIX-1-linux.tar.gz"
  printf 'other' >"$work/sums/unrelated.txt"
  local file
  file="$(write_checksums "$work/sums")"
  assert_eq "write_checksums path" "$work/sums/$STB_CHECKSUM_FILE" "$file"
  assert_eq "write_checksums line" \
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  $STB_ARCHIVE_PREFIX-1-linux.tar.gz" \
    "$(cat "$file")"
  mkdir -p "$work/empty"
  write_checksums "$work/empty" 2>/dev/null
  assert_fails "write_checksums empty" $?
}

test_brand_macos_app() {
  local app="$work/Brand.app"
  mkdir -p "$app/Contents"
  cat >"$app/Contents/Info.plist" <<'PLIST'
<dict>
	<key>CFBundleName</key>
	<string>Godot</string>
	<key>CFBundleDisplayName</key>
	<string>Godot</string>
	<key>CFBundleExecutable</key>
	<string>Godot</string>
</dict>
PLIST
  brand_macos_app "$app" "Test Name"
  assert_eq "brand_macos_app ok" 0 $?
  assert_eq "brand_macos_app name" 2 "$(grep -c '<string>Test Name</string>' "$app/Contents/Info.plist")"
  assert_eq "brand_macos_app keeps executable" 1 "$(grep -c '<string>Godot</string>' "$app/Contents/Info.plist")"
  brand_macos_app "$work/Missing.app" 2>/dev/null
  assert_fails "brand_macos_app no plist" $?
  mkdir -p "$work/Bare.app/Contents"
  echo "<dict></dict>" >"$work/Bare.app/Contents/Info.plist"
  brand_macos_app "$work/Bare.app" 2>/dev/null
  assert_fails "brand_macos_app no keys" $?
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/release.sh' && declare -F" | awk '{ print $3 }'); do
  if ! declare -F "test_$fn" >/dev/null; then
    echo "FAIL coverage: $fn has no test_$fn"
    failures=$((failures + 1))
  fi
done

# Run every test_* function defined above, so a new test cannot be forgotten.
for t in $(declare -F | awk '$3 ~ /^test_/ { print $3 }'); do
  "$t"
done
if [ "$failures" -gt 0 ]; then
  echo "$failures release helper check(s) failed"
  exit 1
fi
echo "release helper tests passed"
