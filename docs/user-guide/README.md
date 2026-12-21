# Sim Track Builder user guide

Sim Track Builder is a desktop app for building race tracks for **Formula Libre** and
**Assetto Corsa**. You draw the track top-down from straights and corners, shape its hills,
add kerbs, walls, trees, pits and timing, check it in 3D, and export it.

| Page | Read it for |
| --- | --- |
| This page | Install, a tour of the window, and your first track from start to export |
| [The tools](tools.md) | Every tool card in the editor, one by one |
| [Exporting](export.md) | Every export preset and option, Blender, and putting the result in the sim |

## 1. Install

Pick the download for your computer from the Releases page, then follow the steps for it in
[Installing Sim Track Builder](../TESTING-THE-APP.md). The test builds are unsigned, so
Windows and macOS warn you once; that page shows how to get past the warning.

| Your computer | Download |
| --- | --- |
| Windows 10 or 11 | `sim-track-builder-<version>-windows-setup.exe` |
| macOS 11 or newer | `sim-track-builder-<version>-macos.dmg` |
| Linux, 64-bit x86 | `sim-track-builder-<version>-linux-x86_64.AppImage` |

Start the app. **Help > About** shows the version. Nothing else needs installing for a quick
export. A polished export needs Blender, which the app can download for you (see
[Exporting](export.md#blender)).

## 2. The window

- **Menu bar** (top): File, Edit, View, Tools and Help, and a **Search** button
  (`Ctrl+K`, `Cmd+K` on macOS) that finds any tool or command by name.
- **Tool dock**: one icon per tool, in four groups: Layout, Shape, Surfaces and Race. Click
  an icon, or press its key, to open that tool's card.
- **Views** (`Ctrl+1`, `Ctrl+2`, `Ctrl+3`): **Map** (the top-down editor), **Elevation**
  (the side view along the lap) and **3D preview** (the track as it will export).
- **Cards**: the tool you picked shows its settings in a card. Most cards have an **Edit**
  switch; while it is on, clicking the map or road adds and moves that tool's objects.
- **Layers**: View > Layers shows or hides each kind of object on the map.
- **Problems**: when something cannot be built (a wall that does not fit, an area that
  fails), it is listed with a button that centres the map on it. Fix these before exporting.

Map keys: `Q` and `E` turn the map, drag to pan, wheel or pinch to zoom, `F` fits the whole
track in view and `R` turns the map back to north. **Help > Keyboard shortcuts** lists every
key. `Ctrl+Z` undoes and `Ctrl+Shift+Z` (or `Ctrl+Y`) redoes, as many steps as you need.

## 3. Your first track, install to export

1. **Start.** Choose **File > New track**, or **File > Open preset** for one of the bundled
   example layouts (a hairpin onto a long straight, esses, an indoor kart hairpin and so on).
2. **Lay out the road** (tool **Track**, key `1`). Add straights and corners to the
   elements list and set each one's length, turn and radius. Watch the map as the road
   grows. See [Track](tools.md#track).
3. **Close the loop.** Press **Auto-close** so the ends join into a circuit and cars can run
   laps. For a hill climb or sprint tick **Point-to-point** instead.
4. **Mark the start.** Tick **Start/finish here** on a straight, or drag the checkered line
   along it.
5. **Add hills** (**Elevation**, `H`) by adding points along the road edges. Use
   **Road profile** (`C`) to crown or bank the road.
6. **Dress the edges.** Place default kerbs (`K`), drivable areas such as grass, gravel and
   sand (`A`), land terrain (`T`), walls (`W`), trees (`V`) and decor (`D`).
7. **Race features.** Add a pit lane (`P`), the grid and pit boxes (`G`) and sector lines
   (`S`). A racing line (`L`) is optional; AI cars use it.
8. **Check it.** Switch to the **3D preview** and fly around. Clear everything in the
   Problems list.
9. **Save.** `Ctrl+S` writes a `.stbtrack` file. Track files always store metres.
10. **Export.** `Ctrl+E` opens the Export dialog. Keep the **Quick AC** preset for a first
    run, give the track an id (the folder name), choose a folder and press **Export**. The
    result is a folder you copy into the sim. See [Exporting](export.md).

## 4. Preferences

**File > Preferences** (`Ctrl+,`) has General, Editor and Export pages: units (metric or
imperial; lengths and speeds are shown in them, files stay in metres), the preferred views,
and the Blender status for polished exports.

## 5. If something goes wrong

- **Help > Message history** shows recent messages and errors; **Copy details** on a failed
  export copies the reason.
- The export console (File menu, **Export Console**) shows the progress of a polished export.
- To report a problem, say the version, what you did, what you expected and what happened.
  Attach the `.stbtrack` file. See [Reporting a problem](../TESTING-THE-APP.md#reporting-a-problem).
