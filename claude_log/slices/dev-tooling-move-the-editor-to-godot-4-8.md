# Dev tooling: move the editor to Godot 4.8

**Done when:** the editor runs on Godot 4.8 with full unit, smoke and visual gates green, and the viewer shares the editor's Godot download

**Status:** <in progress | merged (PRs #N, #N)>: write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

<A few lines a later thread needs: what the feature does, where the code lives
(modules, scripts, tests), and how it is saved or exported.>

## Follow-ups

- <Anything left open, or "None".>

## Result (PR #534)

- Editor pin moved 4.7.2 to 4.8 in `scripts/godot/pins.env`; one pin now serves the editor, the runtime add-on and the viewer (`GODOT_RUNTIME_*` removed; `runtime` stays as a track name that means the same Godot).
- Godot 4.8 no longer emits `toggled` when `button_pressed` is set on a disabled button; six panel tests relied on it. They now use `Helpers.press`.
- The extension stays on `api-4-7`: godot-rust 0.5.6 has no `api-4-8`. Revisit when it does.
- Matt's PC launchers (`launch_editor.ps1`, in the project files) now read the pin and download 4.8 on first run.
- Status: merged after review; no follow-ups.
