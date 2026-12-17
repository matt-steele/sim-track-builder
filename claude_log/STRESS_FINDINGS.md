# Editor stress test findings (2026-12-17)

Method: a seeded random-edit harness on the Rust editor model (`stb_core::editor::Editor`): about 150 seeds
of 200 steps over the 7 presets. Each step is a random edit (add, remove, change kind, set any
field to extreme values, widths, rotate, reverse, auto-close, duplicate, move, split, kerbs, walls,
terrain points, elevation, sector lines, pit lane, start line, undo and redo storms). After every
step the save text is reopened and must round-trip, and every 25 steps a full export is built.
At the end every undo is run, then every redo, and the document must be identical.

Not covered: the Godot UI itself (no Godot binary was available in this session), so clunky or
unintuitive UI behaviour still needs a hands-on pass with a built app.

## Results

| # | Finding | Severity | Status |
| --- | --- | --- | --- |
| 1 | An element width outside 5 to 20 m (reachable by a hand-edited file or the model API) is accepted; the next edit aborts the process with a 2 TB allocation. | Crash | Fixed in this slice |
| 2 | Export of a layout whose area or road edges cross prints a spade triangulation panic message to stderr before the friendly "road or area edges cross" error. It is caught, so nothing breaks, but the noise is misleading. | Cosmetic | Open |
| 3 | Export errors name the problem but not where: "kerb k11 ends before it starts", "area Gravel trap 3 too short". The editor does not show these before export. | Usability | Open |
| 4 | A point-to-point track with a pit lane is only refused at export ("a pit lane is not supported yet"). The editor lets the pit lane be added to a point-to-point track without warning. | Usability | Open |
| 5 | Edits can leave kerbs, areas or sector lines in states that only fail at export (kerb backwards after an element is removed, sector too short). They could be flagged live. | Usability | Open |

No other panics, round-trip differences, or undo/redo mismatches were found.
