#!/usr/bin/env bash
# Unit tests for scripts/lib/installer.sh: one test per function (NFR-10). Offline:
# downloads use file:// URLs and pins come from a fixture file.
# Usage: scripts/tests/test-installer-lib.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-installer-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# A pins fixture so the tests never depend on the real Godot version.
printf 'hello' >"$work/tool"
tool_sum="$(sha256sum "$work/tool" | cut -d' ' -f1)"
cat >"$work/pins.env" <<PINS
GODOT_LINUX_BIN=Godot_v9_linux.x86_64
GODOT_MACOS_BIN=Godot.app/Contents/MacOS/Godot
GODOT_WINDOWS_BIN=Godot_v9_win64_console.exe
APPIMAGETOOL_URL=file://$work/tool
APPIMAGETOOL_SHA256=$tool_sum
APPIMAGE_RUNTIME_URL=file://$work/tool
APPIMAGE_RUNTIME_SHA256=$tool_sum
PINS
export STB_PINS_FILE="$work/pins.env"
# shellcheck source=scripts/lib/installer.sh
. "$here/../lib/installer.sh"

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

# Builds a small fake release bundle folder and prints its path.
make_bundle() {
  local b="$work/bundle-$1"
  mkdir -p "$b/godot-app" "$b/project" "$b/tools" "$b/LICENSES"
  echo "$1" >"$b/VERSION"
  touch "$b/README.txt" "$b/project/project.godot"
  echo "$b"
}

test_installer_name() {
  assert_eq "installer_name windows" sim-track-builder-1.2.3-windows-setup.exe "$(installer_name 1.2.3 windows)"
  assert_eq "installer_name macos" sim-track-builder-1.2.3-macos.dmg "$(installer_name 1.2.3 macos)"
  assert_eq "installer_name linux" sim-track-builder-1.2.3-linux-x86_64.AppImage "$(installer_name 1.2.3 linux)"
  installer_name 1.2.3 plan9 2>/dev/null
  assert_fails "installer_name unknown" $?
}

test_numeric_version() {
  assert_eq "numeric_version release" 0.2.0 "$(numeric_version 0.2.0)"
  assert_eq "numeric_version dev" 0.2.0 "$(numeric_version 0.2.0-dev.abc1234)"
}

test_numeric_version_4() {
  assert_eq "numeric_version_4" 0.2.0.0 "$(numeric_version_4 0.2.0-dev.abc1234)"
}

test_render_template() {
  printf 'a=@A@ b=@B@\n' >"$work/t.in"
  render_template "$work/t.in" "$work/t.out" "A=1" 'B=x|y&z\w'
  assert_eq "render_template ok" 0 $?
  assert_eq "render_template values" 'a=1 b=x|y&z\w' "$(cat "$work/t.out")"
  render_template "$work/t.in" "$work/t2.out" "A=1" 2>/dev/null
  assert_fails "render_template unfilled" $?
  render_template "$work/none.in" "$work/t3.out" 2>/dev/null
  assert_fails "render_template missing template" $?
}

test_unpack_bundle() {
  local b
  b="$(make_bundle 1)"
  tar -czf "$work/b.tar.gz" -C "$work" "$(basename "$b")"
  assert_eq "unpack_bundle tar" "$work/u1/$(basename "$b")" "$(unpack_bundle "$work/b.tar.gz" "$work/u1")"
  if command -v zip >/dev/null 2>&1; then
    (cd "$work" && zip -qr b.zip "$(basename "$b")")
    assert_eq "unpack_bundle zip" "$work/u2/$(basename "$b")" "$(unpack_bundle "$work/b.zip" "$work/u2")"
  fi
  unpack_bundle "$work/nothing.tar.gz" "$work/u3" 2>/dev/null
  assert_fails "unpack_bundle missing" $?
}

test_copy_payload() {
  local b
  b="$(make_bundle 2)"
  copy_payload "$b" "$work/payload"
  assert_eq "copy_payload ok" 0 $?
  assert_eq "copy_payload version" 2 "$(cat "$work/payload/VERSION")"
  rm -rf "$b/tools"
  copy_payload "$b" "$work/payload2" 2>/dev/null
  assert_fails "copy_payload missing part" $?
}

test_stage_appdir() {
  local b
  b="$(make_bundle 3)"
  stage_appdir "$b" "$work/AppDir" 3.0.0
  assert_eq "stage_appdir ok" 0 $?
  assert_eq "stage_appdir AppRun runs the pinned binary" 1 \
    "$(grep -c 'Godot_v9_linux.x86_64 --path' "$work/AppDir/AppRun")"
  [ -x "$work/AppDir/AppRun" ] || { echo "FAIL stage_appdir: AppRun not executable"; failures=$((failures + 1)); }
  assert_eq "stage_appdir desktop version" 1 "$(grep -c 'X-AppImage-Version=3.0.0' "$work/AppDir/$STB_APPIMAGE_PREFIX.desktop")"
  [ -f "$work/AppDir/$STB_APPIMAGE_PREFIX.png" ] || { echo "FAIL stage_appdir: no icon"; failures=$((failures + 1)); }
  rm -rf "$b/project"
  stage_appdir "$b" "$work/AppDir2" 3.0.0 2>/dev/null
  assert_fails "stage_appdir incomplete bundle" $?
}

test_stage_macos_app() {
  local b app="$work/Test.app"
  b="$(make_bundle 4)"
  stage_macos_app "$b" "$app" 4.1.0-dev.abc1234
  assert_eq "stage_macos_app ok" 0 $?
  assert_eq "stage_macos_app plist numeric version" 1 "$(grep -c '<string>4.1.0</string>' "$app/Contents/Info.plist")"
  assert_eq "stage_macos_app plist full version" 1 "$(grep -c '<string>4.1.0-dev.abc1234</string>' "$app/Contents/Info.plist")"
  assert_eq "stage_macos_app launcher" 1 "$(grep -c 'Godot.app/Contents/MacOS/Godot' "$app/Contents/MacOS/launcher")"
  [ -x "$app/Contents/MacOS/launcher" ] || { echo "FAIL stage_macos_app: launcher not executable"; failures=$((failures + 1)); }
  [ -f "$app/Contents/Resources/icon.icns" ] || { echo "FAIL stage_macos_app: no icon"; failures=$((failures + 1)); }
  assert_eq "stage_macos_app plist icon" 1 "$(grep -c '<string>icon</string>' "$app/Contents/Info.plist")"
  [ -f "$app/Contents/Resources/project/project.godot" ] || { echo "FAIL stage_macos_app: no project"; failures=$((failures + 1)); }
}

test_render_windows_script() {
  render_windows_script 'C:\b' 'C:\out' 5.0.0 "$work/setup.iss"
  assert_eq "render_windows_script ok" 0 $?
  assert_eq "render_windows_script windowed exe" 3 "$(grep -c 'Godot_v9_win64.exe' "$work/setup.iss")"
  assert_eq "render_windows_script output name" 1 "$(grep -c '^OutputBaseFilename=sim-track-builder-5.0.0-windows-setup$' "$work/setup.iss")"
  assert_eq "render_windows_script icon" 1 "$(grep -c '^SetupIconFile=.*icon.ico$' "$work/setup.iss")"
  render_windows_script 'C:\b' 'C:\out' 5.0.0 "$work/setup2.iss" 'C:\icons\a.ico'
  assert_eq "render_windows_script icon override" 1 "$(grep -c '^SetupIconFile=C:.icons.a.ico$' "$work/setup2.iss")"
  assert_eq "render_windows_script version info" 1 "$(grep -c '^VersionInfoVersion=5.0.0.0$' "$work/setup.iss")"
}

test_fetch_appimage_runtime() {
  printf 'hello' >"$work/tool"
  fetch_appimage_runtime "$work/runtime"
  assert_eq "fetch_appimage_runtime ok" 0 $?
  printf 'tampered' >"$work/tool"
  fetch_appimage_runtime "$work/runtime2" 2>/dev/null
  assert_fails "fetch_appimage_runtime bad checksum" $?
  printf 'hello' >"$work/tool"
}

test_sign_artifact() {
  echo "x" >"$work/f.bin"
  assert_eq "sign_artifact unsigned" "unsigned: f.bin (no STB_SIGN_LINUX_CMD set)" "$(sign_artifact linux "$work/f.bin")"
  STB_SIGN_LINUX_CMD="touch" sign_artifact linux "$work/signed.marker" >/dev/null
  [ -f "$work/signed.marker" ] || { echo "FAIL sign_artifact: hook did not run"; failures=$((failures + 1)); }
  STB_SIGN_LINUX_CMD="false" sign_artifact linux "$work/f.bin" 2>/dev/null
  assert_fails "sign_artifact hook failure" $?
}

test_missing_installers() {
  mkdir -p "$work/inst"
  assert_eq "missing_installers all" "linux windows" "$(missing_installers "$work/inst" 1.0.0 | tr '\n' ' ' | sed 's/ $//')"
  touch "$work/inst/$(installer_name 1.0.0 linux)"
  assert_eq "missing_installers windows only" windows "$(missing_installers "$work/inst" 1.0.0)"
  touch "$work/inst/$(installer_name 1.0.0 windows)"
  assert_eq "missing_installers none" "" "$(missing_installers "$work/inst" 1.0.0)"
}

test_fetch_appimagetool() {
  fetch_appimagetool "$work/fetched"
  assert_eq "fetch_appimagetool ok" 0 $?
  [ -x "$work/fetched" ] || { echo "FAIL fetch_appimagetool: not executable"; failures=$((failures + 1)); }
  printf 'tampered' >"$work/tool"
  fetch_appimagetool "$work/fetched2" 2>/dev/null
  assert_fails "fetch_appimagetool bad checksum" $?
}

# Every helper in the library must have a test_<name> here.
for fn in $(grep -oE '^[a-z_0-9]+\(\)' "$here/../lib/installer.sh" | tr -d '()'); do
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
  echo "$failures installer helper check(s) failed"
  exit 1
fi
echo "installer helper tests passed"
