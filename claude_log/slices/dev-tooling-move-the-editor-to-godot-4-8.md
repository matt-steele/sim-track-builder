# Dev tooling: move the editor to Godot 4.8

**Done when:** the editor runs on Godot 4.8 with full unit, smoke and visual gates green, and the viewer shares the editor's Godot download

**Status:** merged (PR #534)

## What exists now

- `scripts/godot/pins.env` pins Godot 4.8 once. The editor, the runtime add-on (`stbg_runtime`) and the viewer all use it; the `GODOT_RUNTIME_*` pins are gone, and the `runtime` track name in `scripts/lib/release.sh` and `fetch-godot.sh` now means the same Godot.
- The extension stays on the `api-4-7` feature: godot-rust 0.5.6 has no `api-4-8`, and a 4.7-API extension loads on 4.8.
- Godot 4.8 does not emit `toggled` when `button_pressed` is set on a disabled button. Six panel tests relied on that. `Helpers.press` (`godot/tests/helpers.gd`) now presses a button only if it is enabled and returns whether it could; the panel tests call `refresh()` first and `check` the result.
- Matt's PC launcher `launch_editor.ps1` (project files, `machine/dev-launchers/`) reads the pin and downloads 4.8 on first run; `scripts/windows/launch-viewer.ps1` does the same from the repository.

## Follow-ups

- macOS: 4.8 ships separate arm64 and Intel zips instead of one universal zip, so the pin is now Apple silicon only and an Intel Mac cannot run the editor release. macOS jobs do not run on pull requests, so check the first run on main. See `decisions/dev-tooling-macos-pin-is-apple-silicon-only.md`.
- Move the extension to `api-4-8` when godot-rust offers it.
