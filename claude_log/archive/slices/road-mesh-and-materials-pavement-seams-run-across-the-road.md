# Road mesh and materials: pavement seams run across the road (T-225)

**Done when:** every pavement seam in the export and the 3D preview runs square across the road, never along one world direction

**Status:** merged (PR #328); look to be judged on Matt's PC and in AC

## What exists now

- **Cause**: the "seams" Matt liked were long cracks in the Poly Haven asphalt photo. The detail layer is tiled in world X and Z (as AC's multilayer shader does), so every crack ran the same world direction.
- **Fix**: the cracks are painted out of `assets/textures/asphalt.png` (filled from a horizontally shifted copy, so it still tiles; recorded in `manifest.json`). `wear/seams.rs` draws seams into the road's macro image instead. Its rows run along the road and its columns across it, so a seam is square to the edge wherever it falls. `wear/paint.rs` takes the darker of wear, marks and seam. Export and the 3D preview share this path.
- Spacing, jitter, width and darkness are named constants in `seams.rs`; the jitter is hashed from `SEAM_SEED`, so a lap's seams are the same every build.

## Follow-ups

- The pit lane's macro columns stay neutral, so it has no seams (it kept the photo's cracks before; they are gone now).
- The seam grid does not wrap at the lap length, so the spacing at the start line can be short on a circuit.
- Look and spacing to be judged by Matt on screen and in AC.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
