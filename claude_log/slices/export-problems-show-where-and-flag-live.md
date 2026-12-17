# Export: problems show where and flag live (T-256 T-258)

**Done when:** A kerb, area, wall or sector that would fail export is flagged in the editor as soon as the edit makes it so, with its distance round the lap and a click that centres the map on it, and an export refusal names the same place

**Status:** merged (PR #427; #428 trimmed `open_file` so main stayed green)

## What exists now

- `stb_core::editor::problems`: `Editor::export_problems()` returns `Problem { kind, id, message, lap_m, at }`
  for kerbs, areas, walls, sectors and the open road (T-257). `located_message()` adds "(about N m round the lap)".
- `stb-godot` `session/problems.rs`: `Session::problem_views`, and `with_places`, which the export job
  uses to append "Where to look: ..." to a build failure. Bridge: `TrackSession.export_problems()` in `export_api.rs`.
- `godot/ui/problems_panel.gd`: a card under the status line, one button per problem; pressing one calls
  `TrackView.center_on` (keeps zoom and turn). It hides itself when the track has none.
- Nothing is saved; the list is recomputed from the document.

## Follow-ups

- Cost: `export_problems` runs on every refresh (about 8 ms on Cholla Ridge, release). Cache per document revision or skip during drags if edit timings creep up.
- `located_message` counts from the layout's start; sector UI counts from the timing line. Measure from the timing line, or say so in the message, when the two differ.
- `ProblemKind::name` doc lists four names; there are five (`road`).
- A marker on the map at each problem (the list only centres on it).
- Problems from the pit lane's own warnings, and Blender or validator failures, are not in the list.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
