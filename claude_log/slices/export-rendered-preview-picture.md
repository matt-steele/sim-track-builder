# Export: rendered preview picture (T-197)

**Done when:** An AC export's ui/preview.png is a rendered top-down picture of the exported scene (road, kerbs, areas, land, walls), not a flat line drawing.

**Status:** in progress (T-197)

## What exists now

`ui/preview.png` (Content Manager's track picture) is drawn by `stb-core::export::preview::draw_preview` from the built `.kn5` scene, top-down, in the same fit as `outline.png`. Each surface mesh (`ROAD`, `PIT`, `RUNOFF`, `GRAVEL`, `SAND`, `GRASS`, `KERB`, `WALL`, `MARKS`) has one flat colour lit by a fixed sun; the highest surface per pixel wins. Trees and markers are skipped. `outline.png` is unchanged (white lap line). Export code only; nothing is saved in `.stbtrack`.

## Follow-ups

- Supervised check on Matt's PC: open the exported track in Content Manager and look at the picture (queued in the AC test list).
- T-244 (Export to Blender Toolkit) is a separate, later slice.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
