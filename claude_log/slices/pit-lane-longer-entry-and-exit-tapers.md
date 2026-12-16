# Pit lane: longer entry and exit tapers (T-224)

**Done when:** A pit entry and exit can taper, flare and ease into the pit area over hundreds of metres (sliders to 1000 m, typed values to 2000 m), and Cholla Ridge with 400 m flares and area tapers exports with no ground-gaps errors

**Status:** merged (PR #339)

## What exists now

- **Limits:** a merge's `taperM`, `flareM` and `areaTaperM` were capped at 500 m in the data and 200 m on the sliders. `MAX_MERGE_TAPER_M` (2000 m, `pit/check.rs`) is now the data limit for all three and `MERGE_SLIDER_MAX_M` (1000 m, `editor/pit_fields.rs`) the slider top. Nothing is saved differently.
- **A flare longer than its taper works now (the cap Matt saw):** the flare was clamped to the taper (default 20 m), so the opening stopped at about twice the road's width however far the slider went. `pit/flare.rs` keeps opening the lane along the blend after the taper, finishing the flare by the blend's far end so the lane meets the pit area at full width; `ends.rs` starts each blend at the width the flare has reached. Picture: project file `pit-taper/entry-flare-before-after.png`.
- **Land seams are a planar graph:** `ground::land::seam_nodes` now runs the seams through `pslg::planar_graph_with`, so seams that nearly coincide share vertices. A long edge taper puts the lane's seam along the track's own edge a hair away, and `spade`'s `add_constraint_and_split` panicked (cdt.rs:978, like T-143).
- **Test:** `golden_pit_areas.rs::long_tapers_at_the_pit_entry_and_exit_have_no_ground_gaps` (150 m edge taper, 400 m flares and area tapers, saved areas).

## Follow-ups

- An edge taper longer than the run from the merge to the pit body overshoots the body: the lane doubles back and the export gets ground gaps (0.3 m on Cholla at 300 m). The shape's tight-blend warning is the only hint; a clamp or a clear warning would help.
- The flare's far-side widening fades out toward the pit area, so the near edge can still move toward the track slightly if the blend curves back; the stadium test (leave 0) holds.
- A leave angle over 30 degrees and a blend tension handle are not done.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
