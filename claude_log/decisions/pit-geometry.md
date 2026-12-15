# Pit lane geometry slice decisions

Reversible choices made while building the pit lane geometry slice (smooth entry and exit, path widths, pit area width and cross-section), for Matt's review. Own file so parallel threads don't conflict in `DECISIONS.md`.

**Done when:** you can set each pit entry and exit's flare so the lane opens smoothly from the track edge (no square start or end), set the entry/exit and main pit area widths, pick the pit area's cross-section, and the export passes `stb-validate`.

## G 1/3: entry and exit flare (2026-12-15)

- **The cause of the square ends:** the lane's first and last samples sat at the merge at the lane's full width, so its end was cut square against the track. A merge now has `flareM`: the lane opens from a point on the track edge to its full width over that distance, with its near edge held on the track edge, so the lane leaves the racing surface as a wedge. Alternative: angle the whole lane's end into the track (needs a new surface under the track, which the road would overlap).
- **Smoother ramp, not linear:** the width eases with the same smootherstep the blend already uses, so there is no kink where the flare meets the full-width taper.
- **The flare is clamped to the taper** (the build never lets it exceed `taperM`), so the lane is at full width where the blend starts and the blend's ends do not change. Set the taper longer to flare longer. Alternative: a flare added beyond the taper, which would shift every existing merge.
- **The tip is 0.2 m wide, not a point** (`MOUTH_TIP_HALF_M`) so the road mesh has no zero-area triangles.
- **Default 15 m, for old files too** (`DEFAULT_FLARE_M`, the serde default): existing pit lanes open smoothly after an update, which is the point of the change. Set the flare to 0 for the old square start. The default taper is 20 m, so the default flare fits.
- **Entry and exit widths already exist** (`widthM`, the lane's width at the merge, easing to the body's width along the blend); with the flare they are the width of the entry and exit path.
