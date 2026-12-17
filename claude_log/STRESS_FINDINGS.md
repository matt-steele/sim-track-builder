# Editor stress test findings (2026-12-17)

Method: a seeded random-edit harness on the Rust editor model (`stb_core::editor::Editor`): about 150 seeds
of 200 steps over the 7 presets. Each step is a random edit (add, remove, change kind, set any
field to extreme values, widths, rotate, reverse, auto-close, duplicate, move, split, kerbs, walls,
terrain points, elevation, sector lines, pit lane, start line, undo and redo storms). After every
step the save text is reopened and must round-trip, and every 25 steps a full export is built.
At the end every undo is run, then every redo, and the document must be identical.

A second pass drove the real Godot 4.7 app headless under xvfb (software GL) with a script and
screenshots: preset load, an edit and undo storm, the 3D preview, the driver's-eye view (play, scrub,
900 km/h), the Sky button, the pit lane (add and remove 20 times) and the Export settings dialog.
Nothing crashed or logged an engine error, but see findings 6 to 9. The Layers chip and the structures
tool were not reached by this script; they still need a pass.

## Results

| # | Finding | Severity | Status |
| --- | --- | --- | --- |
| 1 | An element width outside 5 to 20 m (reachable by a hand-edited file or the model API) is accepted; the next edit aborts the process with a 2 TB allocation. | Crash | Fixed in this slice |
| 2 | Export of a layout whose area or road edges cross prints a spade triangulation panic message to stderr before the friendly "road or area edges cross" error. It is caught, so nothing breaks, but the noise is misleading. | Cosmetic | Open |
| 3 | Export errors name the problem but not where: "kerb k11 ends before it starts", "area Gravel trap 3 too short". The editor does not show these before export. | Usability | Open |
| 4 | A point-to-point track with a pit lane is only refused at export ("a pit lane is not supported yet"). The editor lets the pit lane be added to a point-to-point track without warning. | Usability | Open |
| 5 | Edits can leave kerbs, areas or sector lines in states that only fail at export (kerb backwards after an element is removed, sector too short). They could be flagged live. | Usability | Open |
| 6 | The floating Selection card stays open over the 3D preview and the driver's-eye view. It covers the top right and hides the end of the drive hint line ("C: look ahead ..."). | Usability | Open |
| 7 | At the default 1280 x 720 window the Export settings dialog is taller than the window: its Done button is cut off at the bottom edge. | Usability | Open (export menu is under change in #395 to #398; recheck after) |
| 8 | A new pit lane on a short first straight (the 48 m preset) is drawn far larger than the straight and reads as a butterfly shape with the road running through it. Nothing says the straight is too short. | Usability | Open (pit lane is under change; T-195/T-214) |
| 9 | Driving the real export through the script (`export_with`) did not finish within 8 minutes under software GL. Not shown to be a bug (CI renders are slow too), but the UI gave no progress to look at in that time; worth a check on real hardware. | Unknown | Open |

No other panics, round-trip differences, or undo/redo mismatches were found.
