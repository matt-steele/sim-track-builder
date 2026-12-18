# Painted lines: worn edge lines, start line and grid boxes

**Done when:** the Cholla r2 export's polished road carries its painted lines in the wear maps (edge lines, dashed pit entry and exit lines, start/finish line, grid boxes with launch rubber), worn by the racing line and drawn through the road diffuse's alpha with the stock shader; the editor's flat MARKS strips on the road are hidden while its pit-lane marks still draw; the `.blend` previews the same; the output checks and budgets pass in CI.

**Tickets:** T-56 (painted line wear). Requirements FR-9, FR-10, FR-13, FR-22, NFR-4, NFR-7.

**Stack:**

1. Markings core, no bpy: the layout in road places from the document (`markings`), drawn and worn in the wear maps (`wear_lines`), the paint in the road diffuse's alpha. No export change yet (T-56).
2. The painted road in the export and the `.blend`: markings in the build plan, the editor's on-road MARKS triangles hidden (its off-road marks kept in a `polish_marks_<n>` mesh), an output check that every hidden MARKS triangle is under paint, the Blender road material mixing paint by the alpha (T-56).

## Status

- PR 1: Cholla r2 layout: both edge lines over the lap, the pit entry dashed on the right (s 3082 to 3115 m) and the exit on the left (s 390 to 432 m), the pit lane's bridge over the road (s 220 to 280 m) ignored, the start line at gate 0 (s 0), 16 grid boxes and 32 launch streaks. Wear maps with lines in about 13 s (was about 10 s).
- PR 2: `stb-plus export` on Cholla r2 passes every check (about 90 s). `MARKS2` (the white edge lines plus the pit boxes) is hidden; its 209 pit-box triangles carry on as `polish_marks_2`; `MARKS1` (the yellow pit line, all off the road) is untouched. 97% of the 6,848 hidden on-road triangles sit on paint (the rest: dash gaps at the pit joins and worn spots); the check asks for 85%.

## AC look check (Matt's supervised run)

- Paint brightness against the asphalt in sun and shade (target off-white, `PAINT_RGB` 0.86).
- The asphalt grain showing through the paint (`PAINT_ALPHA` 0.85), and the alpha blend reading as the community docs say.
- Chipping and rubber over the lines at apexes: not too clean, not too broken.
- Grid boxes: size and place relative to the cars on the grid (front bar 2.6 m ahead of the slot).

## Next

- Grid slot numbers and pit box markings (text and boxes on the pit lane, which is the editor's surface).
