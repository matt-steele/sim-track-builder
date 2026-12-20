# Export: .stbg honours the performance budget (TP-37, TP-38, TP-50, TP-122, STBG-22)

**Done when:** The .stbg export follows the same preset, overrides, car reserve and auto-reduce as the AC export, and the reserve values are re-measured on a full-grid track and confirmed

**Status:** in review (one PR)

## What exists now

The `.stbg` handoff takes the preset, overrides and car reserve through the composed models (scene models in the
Blender build), so the kn5's LODs and cuts already reach its meshes. The scatter is the exception: the handoff carries it
as instance sets, so `stbg/fit.py` (`fit_scatter`) removes the kinds whose kn5 group the auto-reduce cut, then more kinds
(kn5 `DROP_ORDER`) while the handoff is over the track budget. `Extras.preset` turns it on; `Handoff.report` holds the cost
against the budget, the cuts and the problems (prefixed `stbg`), written under `budget` in the stbg entry of the build
report; an overrun fails the build like the kn5's. Measured costs and the confirmed reserves are in the decision file.

## Follow-ups

- A LOD-aware measure (kn5 LOD nodes are exported as plain meshes, `lod_groups` is empty), and cuts to props and
  other non-scatter meshes in the handoff beyond what the kn5 cuts did.
- Car reserves are still planning values (no car models here): NFR-8 needs frame rates on the reference GPU.
