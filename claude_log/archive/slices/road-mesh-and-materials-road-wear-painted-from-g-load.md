# Road mesh and materials: road wear painted from g-load (T-204 to T-208)

**Done when:** an export's road macro wears only where the AI line corners, brakes or accelerates above g thresholds, as spread layers across the road with gradual zone ends and a few seeded rare marks, passes stb-validate, and the 3D preview shows the same wear

**Status:** merged (PRs #313, #314, #318); wear look on Matt's PC and in AC queued (with T-166)

## What exists now

- `stb-core::wear` paints road wear as three layers across the road (spec: project file
  `road-wear-gload/ticket-spec.md`, mockups `mockups/road-wear-gload/`). Export and the
  3D preview share it (`road_wear`).
- `load.rs`: each AI point's cornering, braking and acceleration g, speed, the direction
  of the next corner, and its room either side. `layers.rs`: `Layers` (strength and
  spread of cornering, braking with a tail to the inside, on-throttle) and `density`;
  `zones.rs`: stretched `sin^2` zone ends; `marks.rs`: seeded lock-up streaks and a slide;
  `track.rs`: points placed on the road and resampled; `paint.rs`: the sum into the atlas.
- All thresholds, spreads and mark settings are named constants in those files.
  `WearSettings::rare_marks` switches the marks; the UI and export settings do not expose it yet.

## Follow-ups

- Tuning by eye on the real look (spreads, the 0.4 g throttle threshold, the tail's
  anchor at the entry edge, the 35% stretch), on Matt's PC and in AC (queued with T-166).
- Wire `WearSettings::rare_marks` into the export settings and the Track card.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
