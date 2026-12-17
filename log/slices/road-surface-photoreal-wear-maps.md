# Road surface: photoreal wear maps

**Done when:** the Cholla r2 export's polished road draws a 4096 wear atlas (racing-line rubber from the AI line's loads, lock-up and wheelspin marks, sealed and open cracks, paving seams and lane joints, patch repairs, marbles, edge dust) in its diffuse, a macro normal map and a specular/gloss map from the same layers, all deterministic, the `.blend` previews the same road, and the output checks and budgets pass in CI.

**Tickets:** T-54 (wear core), T-55 (worn road in the kn5 and the .blend); follow-up T-56 (painted line wear). Requirements FR-9, FR-10, FR-13, FR-22, NFR-4, NFR-7.

**Stack:**

1. Wear core, no bpy: racing line and loads per road row, the lap's features, the layers, the three maps (T-54).
2. The worn road in the kn5 (diffuse = wear x AO, `txNormal`, `txMaps`, lighting over the neutral) and the export, and the `.blend` road material mirroring the kn5 road (T-55).

## Status

- Done: #45 and #46 merged 17 Dec. The reviewer's #45 finding (a zero last step on open AI lines loaded the end of point-to-point roads) is fixed with two regression tests.
- Cholla r2 from main (with terrain and scatter): every check passes, Blender build about 195 s, wear maps 4096, textures 65 MiB of the High budget's 1 GiB.
- Cholla r2 Blender build: every check passes, about 155 s (was about 106 s); wear maps 4096 square in about 10 s; textures 56 MiB of the High budget's 1 GiB.
- The Tier 1 road had dropped the wear the editor paints into its own road macro texture (rubber lines and seams); this slice brings wear back, from the same AI line and thresholds.

## AC look check (Matt's supervised run)

- Rubber line: darkness and width through the corners; braking zones before the hairpins.
- Lock-up and wheelspin marks: not too many, not cartoonish.
- Crack sealant and patches: scale and contrast at driving speed.
- Brightness of plain asphalt (should match the Tier 1 road), and the edge dust tone.
- Normal map: bumps not inverted (green channel), gain.

## Next

- T-56: painted line wear on the MARKS lines.
- Rain: CSP RainFX puddle masks could follow the same ruts and patches.
