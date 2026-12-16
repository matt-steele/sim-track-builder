# Edit performance on large tracks (T-161 to T-163, T-183)

Why the editor slows down on a track with many elements, measured on Matt's Laguna Seca
save (61 elements, 63 drivable areas, 40 kerbs, 15 elevation points, a pit lane, a
background photo), and what to do about it in order. Measured 2026-12-16 on the cloud dev
machine (4 cores, release build, Godot 4.7.2 headless), best of several runs. Repeat any
of it with `scripts/time-edit.sh <godot> <track.stbtrack>`.

## Summary

- **The core is not the problem.** An edit in the Rust core takes 0.05 to 13 ms. The
  slow part was everything the editor redraws afterwards.
- **Every edit and every click cost about 430 ms on the map**, and 415 ms of that was
  the *hidden* 3D preview solving the ground under all 63 drivable areas, twice. Fixed
  in T-161: 28 ms now.
- **With the 3D preview showing, every edit cost about 430 ms** after T-161 (840 ms
  before it), because the area ground and the terrain's fit to the road were redone
  even when the edit touched neither. Fixed in T-162: 54 ms now.
- After those two, what is left is a refresh of about 25 ms per edit and the map's own
  drawing; both are listed under "Later" (T-163).

## What happens on an edit

1. A card or the map calls one `TrackSession` method. The core copies the document
   (0.02 ms; the photo is shared, not copied), applies the edit, and rebuilds the
   layout and racing line only for edits that change the road.
2. The card emits `edited`, and `main.gd` runs `refresh()`: all 22 cards re-read their
   values, 12 `sync_*` functions pass editing state to the views, and the map, the
   Elevation view and the 3D preview are told to redraw.
3. A selection (a click on a kerb, an area, a point) emits `selection_changed`, which
   runs the same `refresh()`. A drag runs it once per mouse event.

So one number matters most: the cost of `refresh()`.

## Measurements (Laguna Seca)

### Core edits (Rust only)

| Edit | Time |
| --- | --- |
| Move a kerb end | 0.05 ms |
| Move a drivable area point | 0.14 ms |
| Change a straight's length (layout, hold-still and racing line rebuilt) | 12.5 ms |
| Undo then redo | 17.5 ms |
| Autosave (document and 175 KB photo to disk) | 1.5 ms |
| Build the layout alone | 3.5 ms |

### One `refresh()` on the map, before T-161: 430 ms

| Part | Time |
| --- | --- |
| `sync_runoff_view` (the hidden 3D preview's area ground, solved twice) | **415 ms** |
| The map's `show_session` (reads edges, areas, kerbs, walls and the rest) | 10 ms |
| Drivable areas card | 7 ms |
| Kerbs card | 5 ms |
| Elevation card | 2.7 ms |
| The other 19 cards together | about 4 ms |

The 415 ms came from two property setters on the 3D preview (`runoff_editing`,
`runoff_selected`). Each called `_sync_areas()`, which asks the core for
`runoff_meshes()`: a triangulation of all the areas (121 ms for 11,603 vertices and
19,164 triangles) plus a height solve (55 ms). `main.gd` sets both on every refresh,
whether or not the value changed and whether or not the preview is on screen.

### One edit with the 3D preview showing, before T-161: 840 ms

| Part | Time |
| --- | --- |
| Area ground, three times (the two setters, then the rebuild) | 3 × 200 ms |
| `TerrainPreview.set_track` | 200 ms |
| ... of which fitting the ground to the road (same road as before) | 78 ms |
| ... of which the pit lane | 10 ms |
| Uploading the 30 ground tiles, road, kerbs and walls | about 15 ms |

When the land terrain points change, the natural ground is also rebuilt (180 ms);
that is real work for that edit.

### Drawing the map

With the map redrawn every frame (as a pan or zoom does), `_draw` adds about 2.3 ms of
GDScript per frame headless, and about 15 ms per frame under software OpenGL (which
overstates a real GPU). Each of the 40 kerbs is drawn as one polygon per metre, each of
the 63 areas is triangulated again, and every point is converted to pixels in a
GDScript loop, on every redraw. It is not the main cost today, but it grows with the
track.

### Memory

Nothing found that leaks or grows with edits: undo keeps at most 100 document copies
(about 65 KB each for Laguna, the photo shared between them); the preview reuses its
mesh instances; knob nodes are freed before they are remade.

## Results

`scripts/time-edit.sh` on the Laguna Seca save, best of 10:

| | Before | After T-161 | After T-162 |
| --- | --- | --- | --- |
| A selection on the map | 423 ms | 28 ms | 28 ms |
| An edit on the map | 420 ms | 28 ms | 28 ms |
| An edit with the 3D preview showing | 822 ms | 426 ms | 54 ms |

On the CI fixture (the 5 km circuit with default kerbs and areas): 47, 45 and 143 ms
before; 22, 22 and 116 ms after T-161; 22, 23 and 31 ms after T-162.

The 3D number is for an edit that leaves the areas and the road alone (a kerb end
moved). Dragging an area's point still solves all the area ground (about 185 ms), and
changing the road still refits the terrain (about 80 ms); both are under "Later".

## Plan, in order

1. **T-161, done: the 3D preview does no work while hidden, and a selection never
   re-solves the ground.** GDScript only (`preview_view.gd`).
2. **T-162, done: the 3D preview reuses what did not change.** The area ground is kept
   while the areas' outlines are the same (a kerb, wall or line edit costs no ground
   solve and no upload), the terrain's fit is skipped when the road is the same, and
   only the ground tiles that changed are redrawn.
3. **Later (T-163), biggest first:**
   - **Faster area ground in the core.** 121 ms of triangulation for 11,600 vertices
     is slow; the land had the same symptom in T-029 (the triangulation falling back
     to exact arithmetic on a regular grid) and a staggered fill fixed it. This also
     speeds up export. It touches `stb-core::ground`, which the terrain grading slice
     is changing now, so it waits for that to merge.
   - **Per-area ground, so dragging one area's point re-solves only that area.**
   - **One refresh per frame.** A drag calls `refresh()` for every mouse event; several
     can arrive in one frame. Collect them and refresh once before the frame draws.
   - **Refresh only what changed.** Give the session a revision number per kind of
     data (road, areas, kerbs, ...) so a card or view skips its refresh when its data
     is unchanged, and a selection refreshes only the inspector and the map overlay.
     Saves most of the remaining 25 ms.
   - **Cheaper map drawing.** Build each kerb's stripes and each area's fill once per
     edit as a mesh in map space and let the camera transform it, instead of
     converting and triangulating in GDScript on every pan and zoom frame.
   - **A cancel flag for background exports** (already noted in the live export
     decisions) if live re-export feels slow on long tracks.

## Part 2 (T-162, T-163, T-183), 2026-12-16

Re-measured first: since part 1 the terrain grading slice made the preview's terrain fit
about 0.3 s, and the map's refresh had grown back to about 43 ms. `scripts/time-edit.sh`
now also times an area point edit and a road edit with the 3D preview showing.

| Laguna Seca, best of 10 | Before | Area ground (#242) | Terrain fit (#245) | Wrap-up |
| --- | --- | --- | --- | --- |
| A selection on the map | 43 ms | 16 ms | 16 ms | 12 ms |
| An edit on the map | 43 ms | 29 ms | 30 ms | 18 ms |
| A kerb edit, 3D preview showing | 77 ms | 53 ms | 49 ms | 40 ms |
| An area point edit, 3D preview showing | 283 ms | 63 ms | 64 ms | 52 ms |
| A road edit, 3D preview showing | 650 ms | 393 ms | 96 ms | 83 ms |

Where the time went and what fixed it:

- **Area ground, 210 ms per solve.** 110 ms of the "triangulation" was classifying each
  triangle against every area's ring; a box test first fixed it. The rest went into
  solving clusters of touching areas apart, side by side (19 clusters on Laguna, the
  same ground as one solve), and keeping each cluster's ground until its outlines
  change. A full solve is now about 20 ms; an area point edit re-solves one cluster
  (1 to 11 ms).
- **Area outlines, 14 ms, worked out up to five times per refresh** (the map, the
  Drivable areas card and the preview each asked). Now once per document, resolved side
  by side (6 ms).
- **Terrain fit, about 300 ms.** Split into row bands on threads (about 115 ms), and run
  on a worker with the preview showing the old ground until the new one arrives.
- **Pit lane, 12 ms on every preview redraw.** Now kept per document.
- **Kerbs card, 4.6 ms per refresh,** rebuilt 40 buttons each time; it reuses them now.
  The map draws the kerb blocks as one triangle array in map metres under the camera's
  transform, instead of converting every point on each pan or zoom frame.

Memory: the per-cluster ground holds only the current clusters; each per-document cache
holds one document copy (about 65 KB on Laguna, the photo shared); a background fit holds
one copy of the natural heightfield (about 1.3 MB), dropped when superseded. The worker
thread is joined when the preview is freed.
