# Exporting

**File > Export...** (`Ctrl+E`) opens the Export dialog. `Ctrl+Shift+E` repeats the last
export without the dialog.

The pipeline is: the editor builds all the geometry; Blender only polishes it; then the
package for the sim is written.

```
Editor  ->  Blender polish scene  ->  .kn5 (Assetto Corsa, Formula Libre)
                                  ->  .stbg (Formula Libre native)
```

A **Quick** export skips Blender and writes the Assetto Corsa folder straight from the editor.

## The dialog

| Option | What it does |
| --- | --- |
| **Preset** | Fills in the outputs for you (table below). Ticking boxes by hand that match no preset shows **Custom**. |
| **Outputs** | **.kn5** (Assetto Corsa and Formula Libre) and **.stbg** (Formula Libre native). Both need Blender. A **Preview exe** box is shown but is planned, not available yet. |
| **Destination** | **Track id (folder name)**: the name of the folder written, and the track's id in the sim. If the id is not allowed the dialog offers a **Use "..."** fix. **Export into folder**: where that folder is created. The app remembers your choice. |
| **Blender strip** | Shown when the preset needs Blender: its status and a one-click download or install. |
| **Quick AC export instead** | A button shown when Blender is not ready. Exports without it. |
| **Re-export after each change** | Quick AC only: writes the export again after every edit, so the sim can reload as you work. |

Press **Export** to start. The status line shows **Exporting...** and then
**Exported at <time>** or **Export failed at <time>**; on a failure, **Copy details** copies the reason.

## Presets

| Preset | Blender? | Writes |
| --- | --- | --- |
| **Quick AC** (default) | No | An Assetto Corsa track folder, straight from the editor. It also loads in Formula Libre. |
| **AC polished** | Yes | The `.kn5` package, polished. |
| **Formula Libre** | Yes | The `.stbg` package. |
| **Everything** | Yes | Both `.kn5` and `.stbg`. |
| **Blender packet** | No | A work packet for a Blender project: the contract JSON, height data, the AC zip, an aerial photo, a save and checksums. For hand-polishing in Blender. |

## Blender

Polished presets run Blender in the background. The status strip in the Export dialog (and the
Export page in Preferences) says one of: *not installed*, *downloading*, *found Blender
x.y*, or *ready*. The app needs a specific Blender series; the strip names it. Press the
strip's button to download it beside the app, or set the `STB_BLENDER` environment variable
to a Blender of that series. Downloads can be cancelled.

## Performance

The **Performance** group (in the track's export settings) picks the **Low**, **Medium** or
**High** preset for a polished export: how much scenery it keeps and how far it is drawn. You
can override individual limits (leave a box empty to keep the preset's value):

| Override | Meaning |
| --- | --- |
| Max triangles | Triangle budget |
| Max draw calls | Draw call budget |
| Max materials | Material budget |
| Scatter density (%) | How much scatter scenery is kept |
| LOD scale (%) | How far detail levels reach |

Each box shows its allowed range when you hover it. The choice is saved with the track.

## Before you export

- Clear the **Problems** list; anything that cannot be built is reported there.
- **File > Track Info...** holds the **Track details** that show in Assetto Corsa's track
  list: display name, country, city, description, tags, author and version. It also has the
  **Biome** (**Auto**, **arid** or **temperate**, which chooses how the land is dressed) and
  the **Wall round the edge of the map** switch. Press Enter or leave a field to save it.
- Exports keep their textures within a size budget; a request for oversize textures is
  scaled down automatically.

## Using the result

- **Assetto Corsa:** copy the exported track folder (named by the track id) into
  `assettocorsa/content/tracks/`. Start the game and choose the track.
- **Formula Libre:** it loads the same AC1 folder; the `.stbg` package is its native format.
