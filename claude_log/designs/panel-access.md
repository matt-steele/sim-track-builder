# Tool and panel access (approved 2026-12-15)

Matt picked **C+ "Floating with menu bar"** from four directions (rail and drawer, workflow stages, floating canvas-first, one smart panel). The clickable mockup is published as an artifact; its source is in the project files at `mockups/panel-access/index.html` (tab "C+"). Scope: how tools and context panels are reached and shown, not what is inside any tool.

![C+ with the File menu open](panel-access-file-menu.png)

## Layout

- **Map fills the window.** No docked side columns. The old left stack of cards and the always-on right inspector are gone.
- **Menu bar** on top (about 34 px): app name, then **File, Edit, View, Tools, Help**. Right side: the open file name, the last export (target and time, plus live re-export state), and a Search (Ctrl+K) button.
  - **File**: New track (Ctrl+N), Open… (Ctrl+O), Open recent ▸, Open preset ▸, Save (Ctrl+S), Save as… (Ctrl+Shift+S), Export to *current target* (Ctrl+E), **Export to ▸** (a list of export modules, today only Assetto Corsa, which Formula Libre also loads; more simulators later), Export settings… (track id, folder, live re-export), Preferences… (Ctrl+,), Quit.
  - **Edit**: Undo, Redo, Delete selected, Deselect (Esc).
  - **View**: Map, Elevation, 3D preview (Ctrl+1 to 3), Fit view (F), North up (R), Search tools and commands (Ctrl+K).
  - **Tools**: every editing tool with its shortcut key.
  - **Help**: Keyboard shortcuts, About.
  - On macOS the menus should go into the system menu bar (Godot's native global menu).
- **Preferences dialog**: left page list (General, Editor, Export, Appearance). General has **Units: Metric / Imperial** (display only; files always store metres) with a live example. The other pages are placeholders. Changes apply at once and persist (the existing `user://preferences.cfg`).
- **View switch**: three icons (Map, Elevation, 3D preview) stacked vertically in a fixed floating column at the **top-right** corner, with tooltips.
- **Tool dock**: a floating bar at the bottom centre with one icon per editing tool, grouped in build order (Layout: Elements, Track, Background photo · Shape: Elevation, Road profile · Surfaces: Kerbs, Drivable areas, Land terrain, Walls · Race: Racing line, Grid and pits, Pit lane, Timing). **Export is not in the dock**; it lives in File.
- **Tool card**: the one open tool floats as a card at the top-left of the map. Clicking its dock icon again, its ×, or Esc closes it.
- **Inspector**: appears only while something is selected, as a floating card beside the selected object on the map (kept clear of the view column and window edges). It follows a new selection. **Pin** docks it at the top-right (left of the view column). Esc or a click on empty map deselects and hides it.

## Behaviour

- **One active tool at a time.** Opening a tool is its edit mode; this replaces the per-card "Edit on map" switches.
- **Clicking an object on the map** selects it, shows its inspector and, if a tool card is open, switches it to that object's tool.
- **Keys**: one key per tool, avoiding the map's Q, E, F and R (mockup: 1 Elements, 2 Track, B photo, H elevation, C profile, K kerbs, A areas, T terrain, W walls, L line, G grid, P pit lane, S timing). Esc backs out one level (palette, then selection, then tool). Ctrl+K opens a command palette that finds tools, objects on the track and commands such as Auto-close or Place default kerbs.
