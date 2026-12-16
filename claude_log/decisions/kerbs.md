# Kerbs (T-020)

Reversible choices for the kerbs slice (SURF-1), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: kerbs can be placed by stretch and side (with width, height and profile, defaults at every apex and corner exit), save in `.stbtrack` with undo, export as `KERB` meshes that share the road's edge vertices and pass `stb-validate` in CI, and are edited from a Kerbs card on the map.

## Model (Kerbs 1/3, 2026-12-15)

- **Superseded 2026-12-16 (Kerbs: outside the track edge, see `DECISIONS.md`): kerbs now lie outside the road edge.** Original choice: **a kerb lies on the road's outermost strip, inside its edge**, not beyond it. Its outer edge is the road edge and both its edges are flush with the road, so the road, the drivable areas and the land keep meeting exactly where they do now (no new seams for `ground-gaps` to find). The road beside a kerb narrows by the kerb's width. Alternative: kerbs outside the edge, widening the drivable strip; that needs the areas and the land to seam to the kerb instead of the road, a much larger change. Revisit if Matt wants track limits painted inside the kerbs.
- **Saved as `kerbs`**: a list of `{id, side, start, end, widthM, heightM, profile}`, anchored by stations (element id and fraction) like the drivable areas, so kerbs follow layout edits. Removing an element drops the kerbs with an end on it (undo brings them back); reversing the track keeps them on the ground (ends swap, fractions flip, side flips).
- **Three profiles**: `flat` (painted, no rise), `rounded` (a sine hump, highest in the middle) and `ramp` (rises to its top at 80% of the width, then drops back to the road edge, a sawtooth kerb). All are flush at both edges for the seam reason above.
- **Numbers**: default width 1.2 m (0.3 to 3 m), default height 5 cm (0 to 15 cm), default profile rounded. A kerb never covers more than 40% of the road's half width (`MAX_ROAD_SHARE`), so a wide kerb on a narrow road is trimmed rather than refused. Each end tapers over 2 m (`TAPER_M`, or a third of a short kerb), so the narrowing road has no step. At most 256 kerbs a track.
- **Default placement** ("Place default kerbs", one undo step, replaces every kerb): for each corner the layout finds (a chicane gives two), an apex kerb on the inside from halfway into the turn-in to halfway out of the last apex, and an exit kerb on the outside from there to 12 m past the corner's end (`EXIT_RUN_M`). Stretches under 4 m are left out. On a circuit, kerbs may run through the start line; on an open layout they stop at its ends. Alternatives considered: entry kerbs on the outside at turn-in too (left out to match SURF-1's "apexes and exits"; easy to add later), or placing kerbs from the racing line's own apex points (the layout's corner apexes are simpler and don't move when the line is edited).
- **Where two kerbs overlap on one side, the wider one wins** there, with its height and profile.

## Export (Kerbs 2/3, 2026-12-15)

- **The road ribbon is cut, not overlapped.** Where a kerb is, the road's lateral range stops at the kerb's inner edge, and the kerb mesh fills the strip to the road edge on the same cross-sections, so kerb and road share their edge vertices exactly and no surface is doubled. Alternative: a kerb mesh laid a few mm over the full-width road; simpler, but two collision surfaces at almost the same height make AC pick unpredictably.
- **Kerb meshes are `KERB` collision meshes** (`01KERB<n>`), written after every other ground mesh so tracks without kerbs export byte for byte as before. One mesh per run of kerb per side, split under the vertex limit. A run includes the bare cross-section either side, where it tapers to nothing; triangles that collapse there are left out.
- **`surfaces.ini` now always has a `KERB` section**, appended after SAND so earlier section numbers don't change: Mugello's kerb grip (0.92), valid for laps, a light vibration (gain 0.5, 2 m wavelength, one red and one white block). Starting values to tune in an AC session. KERB is one of AC's built-in surfaces; defining it ourselves means Formula Libre doesn't need to know AC's defaults.
- **Kerb material and texture**: material `kerb` (lit like the road) using a new procedural `kerb.dds`, a red block then a white block along the kerb, 1 m each (`KERB_STRIPE_TILE_M` = 2 m per repeat). Both are written only when the track has kerbs. The material comes last (index 3, or 6 when the track has areas) so existing material indices don't move.
- **Kerb normals follow the hump** (the profile's slope across), so a rounded kerb shades round. Six strips across a kerb.
- **New CI fixture `kerb-circuit.stbtrack`**: the terrain circuit with the default kerbs (8), one changed to a 15 cm ramp, one flat and one 2.5 m wide. `scripts/validate-exports.sh` exports and validates it, and a golden test does the same under `cargo test`; `ground-gaps` passes.
- **Not in this slice**: the 3D preview still drew the road without kerbs; done in Kerbs 4 (below).

## Editor (Kerbs 3/3, 2026-12-15)

- **Kerbs always show on the map**, in red and white blocks one metre long, because they are part of the road. Handles (both ends) and the selected kerb's outline show only while "Edit kerbs" is on, like the other cards' editing modes. Kerbs draw under every other overlay (racing line, pit lane, terrain points).
- **Editing on the map**: drag an end handle to slide that end along its edge (the search stays near where the end is, so it can't jump to another part of the track); press a kerb's strip to select it; "Add kerb" then click near an edge adds a 20 m kerb centred there on the nearer edge. Width, height, profile and side are set in the inspector. Delete removes the selected kerb.
- **"Place default kerbs" replaces every kerb** (one undo step) rather than adding to them, so pressing it twice doesn't stack duplicates. Undo brings hand-made kerbs back.
- **No kerbs in the 3D preview in this PR**; they followed in Kerbs 4 once the track shader work (T-057) had landed.
- **New visual golden `ui_kerbs`**: the first preset with the default kerbs, editing on and the exit kerb selected, zoomed in.

## 3D preview (Kerbs 4, 2026-12-15)

- **The preview draws the export's own kerb meshes.** `stb-core::scene::kerb_meshes` is the mesh half of `kerb_nodes`, built on the preview's 3D road frames, and the preview's road strip is cut with the same `road_range`, so the preview shows exactly the shape AC gets: flush at both edges, rising with the profile between, no doubled surface. Alternative: a separate preview-only kerb mesh; quicker, but it could drift from what is exported.
- **Kerbs use the kerb track shader material** (`TrackShaders.kerb_part()`, the `kerb` material and `kerb.dds` the export writes), so they look as Formula Libre will draw them.
- **Kerbs also draw on open layouts in the preview.** The export needs a circuit, but the editor often has an open section while building. On an open road, kerb runs stop at the road's ends instead of wrapping to the start (`open_runs`); the export is unchanged because its kerbs are always on a closed lap. The lap type wants frame distances below its length and an open road ends on a frame, so the preview takes the lap as 1 m past the last frame (`OPEN_END_SLACK_M`); that length only numbers stripes past a start line, which an open road never crosses.
- **Kerbs that don't fit the layout are left out** of the preview, as they are left out of the map's list.
- **New visual golden `ui_preview_kerbs`**: the first preset with the default kerbs, in the 3D preview, framed on the first kerb from a low angle.

## Editable profile, ribs and colours (T-232 to T-234, 2026-12-16)

- **The profile is a list of points, the presets are starting points.** A kerb's cross-section is straight lines between up to 12 points (`t` across, `rise` as a share of the height) with both edges fixed flush to the ground, so the seams with the road and the ground are untouched. Saved as `profilePoints`, only once edited; a kerb without it uses its preset, so old saves read unchanged. Choosing a preset replaces the points; choosing "custom" keeps the current shape and frees it for editing. Alternative: smooth splines; straight lines are easy to reason about, and the rounded preset is sampled at 9 points (the mesh has a column at each point, so it still looks round).
- **Mesh columns follow the profile.** Each kerb run has 6 even strips plus a column at every profile point of the kerbs on that side, so edited corners are kept in the export and the preview alike (they share `kerb_meshes`).
- **Cross-section data sits in `KerbLook`** (flattened into the kerb's save) and resolves to `KerbShape` on the lap, so ribs and colours add fields there without changing the kerb's other fields.
