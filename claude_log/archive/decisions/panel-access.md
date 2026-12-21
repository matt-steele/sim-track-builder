# Tool and panel access, C+ (build)

Reversible choices made while building the approved C+ design ([`../designs/panel-access.md`](../designs/panel-access.md)), for Matt's review. PRs #138, #140, #141 and C+ 4/4.

Done when: the editor opens with the map filling the window under a File, Edit, View, Tools, Help menu bar; tools open from a floating bottom dock (no Export), Map, Elevation and 3D are stacked icons at the top right, the inspector floats beside a selection and hides when nothing is selected, Preferences switches metric and imperial, and Ctrl+K, single-key tool shortcuts and Esc all work.

## Structure (C+ 1/4)

- **One command list** (`godot/ui/shell/commands.gd`, filled by `editor_commands.gd`) feeds the menu bar, the key handler and the Ctrl+K palette, so a command's name, key and action are written once. Alternative: Godot `Shortcut` resources on each menu item; rejected because the menus would fire shortcuts themselves (double firing with the editor's key handler, and macOS native menus would grab single-key shortcuts while typing).
- **Menus show shortcuts but never run them** (`set_item_shortcut_disabled`). Every key goes through `main.handle_shortcut`. Ctrl means Cmd on macOS (`command_or_control_autoremap`, and either modifier matches).
- **macOS system menu bar** comes from Godot's `MenuBar.prefer_global_menu` (on by default). Not tried on a Mac yet; the app name and status stay in the window bar.
- **Export modules** are scripts extending `ui/shell/export_target.gd` (id, label, note, `start_export`), listed in `export_targets.gd`. Assetto Corsa is the only one and exports through the existing background export. The chosen target is remembered (`export_target` in `preferences.cfg`). Alternative: a Rust-side trait now; deferred until a second simulator needs different writers.
- **File > New track** is a new undoable `TrackSession.new_track` (the default document). **Save** writes back to the opened or saved file and asks for one while untitled; presets and new tracks are untitled. The current file and the last 8 files are remembered in `preferences.cfg`.
- **Export settings** are the old Export card moved into a dialog, unchanged.
- **Icons** are small SVG paths written in `ui/shell/icons.gd`, rasterised once per size at run time, so no image files need importing. Our own drawings, no icon set licence involved.
- **Quit** sends the window's close notification first, so the app state saves as with the close button.

## Floating layout (C+ 2/4)

- **Tool list** in `ui/shell/tools.gd` (id, title, group, key, icon, panel). Keys as in the mockup: 1 Elements, 2 Track, B photo, H elevation, C profile, K kerbs, A areas, T terrain, W walls, L line, G grid, P pit lane, S timing.
- **Opening a tool calls its panel's `set_editing(true)`**; closing or switching turns it off. The panels' own "Edit on map" switches are hidden by the shell (new `shows_edit_switch` flag), not removed, so the panels still work on their own in tests. The photo card gained `set_editing`. Opening Elevation still switches to the 3D preview unless the Elevation view is showing (existing behaviour).
- **Panels move in unchanged**; their first heading is hidden in the tool card because the card's header names the tool.
- **Inspector anchor**: when the selection changes, the inspector is placed beside the map point under the mouse (the click that made the selection) and follows it as the map pans and zooms. With no map point (picked from a list or the palette, or the Elevation view or 3D preview showing) it docks at the top right, as when pinned. Alternative: ask every object for its position; more code per tool for the same result in the common case.
- **One inspector at a time**: when a kerb (or wall, area...) is selected over a selected element, only the more specific one shows. The old right column showed both.
- **Clicking an object while a tool is open switches to its tool** (`tool_switcher.follow_selection`); with no tool open nothing opens, the inspector alone appears.
- **Status messages** (errors, export results) show in a small floating card at the top centre instead of the old left column.
- The dock is lifted 34 px so it clears the map's controls hint along the bottom.

## Palette and keys (C+ 3/4)

- **Palette entries**: tools, every menu command, four palette-only actions (Auto-close the track, Reverse direction, Place default kerbs, Reset racing line), and objects (elements, kerbs, walls). Other objects (areas, terrain points, slices, sector lines) are a follow-up.
- **Ranking**: starts with, then contains, then letters in order; ties keep list order.
- **Esc** backs out one level: selection, then the open tool. The palette and dialogs close themselves on Esc.

## Units (C+ 4/4)

- **`Units.current` is one app-wide setting** read at each refresh, set from preferences at start and when Preferences changes it. Alternative: pass it to every panel; more plumbing for one value. The test runner resets it after each test.
- **Converted**: every attribute slider and number box built from field descriptions (`field_row.gd`), the inspectors' number boxes (`unit_spin.gd`: kerb, wall, terrain, elevation heights, band width, photo distance), list rows, lengths and status messages. Text the core writes (element summaries, errors) is converted by rewriting "<number> m" / "km/h" (`Units.convert_text`), keeping its decimals.
- **Imperial boxes count in tidy steps** (the metric step converted, rounded down to a power of ten: 0.05 m becomes 0.1 ft), so a shown value can round by up to half a step; the stored value only changes when the user edits it.
- **Not converted yet** (follow-up): the map and Elevation view's drawn labels (axis distances, area height labels) and the 3D preview hint.
