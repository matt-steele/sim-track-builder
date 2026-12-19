# Scenery: Auto-place drops the terrain slope rule

- **2026-12-19: **2026-12-19: Auto-place does not check ground slope; items stand on the lowest ground under them at export.** Alternatives: port Blender's 1.2 m maximum-rise check with terrain probes (the editor has no cheap ground probe outside the scene build). Why: keeps Auto-place fast enough to run live; the Problems check can flag steep sites later.
