# Files and preferences: user profile and kerb presets

**Done when:** A user can save the selected road profile slice or kerb as a named preset in a local file, then apply or delete it from the profile and kerb inspectors; presets survive a restart.

**Status:** merged (PR #487)

## What exists now

- The profile slice card and the kerb card each have a "My presets" control (`godot/ui/user_presets_row.gd`): a menu of saved presets (choosing applies it as one undo step), Delete, and a name box with Save (same name replaces).
- Core: `stb-core::presets` (`PresetLibrary`, JSON file, atomic write, a file with unusable contents moved to a free `.bad` name, an unreadable one left alone and saving locked, at most 64 per kind, names up to 40 characters, case-insensitive). `Document::apply_kerb_preset` in `editor/kerb_preset.rs`.
- Session: `session/user_presets.rs` (a change that cannot be written is not kept); bridge `preset_api.rs`; `main.gd` opens `user://user_presets.json` (`Preferences.PRESETS_PATH`).
- Presets hold the shape only: a profile preset is points and pivot, a kerb preset is profile, width, height, points, ribs and colours (not side or ends).

## Follow-ups

- A supervised look at the cards in the running app (no Godot binary was available to screenshot).
