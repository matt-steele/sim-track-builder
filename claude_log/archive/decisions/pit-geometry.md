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

## G 2/3: pit area width and cross-section (2026-12-15)

- **"Pit area width" is one setting that sets every body element's width** (`/bodyWidthM`, virtual, not saved as one number: each element keeps its own `widthM`, so a body with mixed widths still works and the per-element width stays editable in the inspector). The slider shows the first element's width. Alternative: a separate saved field, which would fight the per-element widths.
- **Cross-section is `profile` on the pit lane**, one of the road profile presets (saved by id, `flat` when missing, so old files are unchanged). The lane's frames carry it, so the 3D preview and export both use it; its height scales with the lane's half-width, so it fades out at a flared tip. Alternative: slices along the lane like the main road (more control, much more UI; can come later if wanted).
- **Only Flat and Crowned are offered in the UI** (the file accepts every preset). A camber would leave one edge standing proud of the ground beside the track.
- **A crowned lane is raised so its lower edge sits at the lane's lift (2 cm) above the ground** (`raised_to_edges`), so it crests in the middle and meets the grass and the track edge with no step. Without that, `stb-validate`'s ground-gaps check failed with 6 cm steps. Cost: the crest stands about 14 cm above the ground on a 14 m lane.
- **Entry/exit width needed no new field**: `widthM` per merge already sets it; the new fields only add the flare. The pit panel builds its controls from the field table, so the flare, area width and cross-section appear without Godot changes.
- **New CI-style golden:** `a_wide_crowned_pit_lane_with_long_flares_passes` exports a 14 m crowned lane with 20 m flares and passes `stb-validate`.
