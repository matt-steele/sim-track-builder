# Edges: procedural kerbs and barriers in the .blend and kn5

**Done when:** on Cholla r2, every kerb and wall in the document has a procedural visual mesh in the .blend and the kn5; kerbs share the road's edge vertices and sit within 1 cm of the KERB physics, barriers stand on their physics wall line, the KERB and WALL physics meshes they cover are hidden by their render flags only, and the output checks prove it in CI.

**Tickets:** T-28 (stations and sweep), T-29 (kerbs), T-30 (barriers), T-31 (plan, .blend, kn5 and checks). Requirements FR-7, FR-5, FR-6, FR-13, FR-21, FR-22, NFR-7, NFR-17.

**Stack:** each PR based on the one before.

1. Edge stations on the road's own rows (exact ends, start-line wrap) and a fold-safe section sweep (T-28).
2. Visual kerbs: inner edge shared with the conformed road edge, laid on the KERB physics, the editor's kerb UVs (T-29).
3. Barriers: concrete, armco, tyre wall and catch fence on the physics wall line (T-30).
4. Kerbs and barriers in the build plan, the .blend and the kn5; covered physics hidden and checked (T-31).

## Status

- PR 1 and 2: Cholla r2, 26 kerbs: worst gap to the KERB physics 0.8 mm at quad centres, no misses, 334 outer vertices stepped in (tapered ends), 9,702 vertices, about 5 s.
- PR 3: Cholla r2, 7 walls on 7 physics walls (`05WALL5` to `11WALL11`; the four boundary walls `01WALL1` to `04WALL4` are not document walls and stay as they are): worst face gap 1.5 cm in plan at stations and mid-chords, no misses, 14 meshes, about 2 s.
- PR 4: `stb-plus export` on Cholla r2 passes every output check with 40 edge meshes; the 26 KERB meshes and the 7 matching WALL meshes are hidden (render flags only), the four boundary walls keep drawing. The export takes about 45 s (was about 21 s): building the edges and checking their cover add about 8 s each.

## Next

- A CC0 kerb and barrier pack (the editor's materials are reused for now).
- Speed: the kerb height and cover queries are most of the added time (SurfaceIndex in pure Python).
- Queue for Matt's AC window: the kerbs and barriers look and the stripe phase.
