# 3D preview: title and elevation labels read in full (T-196, T-198)

**Done when:** The title shows the track's own name instead of Untitled when it has no file yet, and no Elevation label is cut off at full-lap zoom.

**Status:** in progress (one PR)

## What exists now

- Title (T-196): `FileActions.file_name()` in `godot/ui/file_actions.gd` shows the file's name, else the track's own name (a preset, say), else "Untitled". Nothing is saved or exported.
- Elevation labels (T-198): `SidePainter.fit_label` in `godot/ui/elevation/side_painter.gd` shortens a band label to its number when the band is narrow instead of cutting it mid-word, and distance labels that would run off the right edge are left out.

## Follow-ups

- The legend ("Right edge") sits under the tool rail at some window widths; not part of T-198.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
