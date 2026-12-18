# Trackside: grounded and varied props

**Done when:** every placed prop on Cholla has a soft contact shadow on the ground under it (blended decal on the probed ground, within every preset's budgets and the props' output check), each marshal post shows its own number in lap order from the start line, and the hoardings cycle through eight fictional, wordless, individually weathered designs, with no extra draw call for the variety.

**Tickets:** T-60, T-61. Requirements FR-25, FR-13, NFR-7.

**Stack:** one PR with a commit per ticket (this thread may push one branch only).

1. T-61: marshal board and hoarding atlases (`stb_plus.library.signs`, `stb_plus.library.hoardings`), `PlacedProp.variant` (rank per rule in lap order), panel UVs into the prop's cell (`stb_plus.props.meshes.in_cell`).
2. T-60: `stb_plus.props.shadows` (contact rectangles, decal grid, draping), `contactShadow` in `props/placement.json`, `prop_contact_shadow` in the catalogue, blended kn5 material (no alpha test, depth not written) and transparent, shadowless nodes, the `.blend` material blending by alpha, the visual check leaving decals out.

**Notes:**

- Cholla r2 Low export passes: 640 of 1,000 draw calls (+10), 0.98M of 1.5M drawn triangles (+2.4k), 46 of 96 materials (+1); no decal left out; props' output check passes.
