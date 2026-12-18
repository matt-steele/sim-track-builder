# Blend size: measure the Game collection's cost

**Done when:** The Game collection's share of the .blend is measured on Cholla and Larkspur and the fix decision is logged

**Tickets:** T-131.

**Stack:** not opened yet.

## What changed

## Status

## Next

## Result (T-131, measured 18 Dec 2026 on main, Blender 5.2.6)

The `.blend` is already zstd-compressed by Blender (magic `28 B5 2F FD`); `compress=True` saves 0.003 MB and gzip of the file saves nothing. Sizes in MB, found by deleting the Game meshes, then the Game images, and saving a copy:

| | Cholla | Larkspur |
| --- | --- | --- |
| `.blend` as built | 160.9 | 171.6 |
| Game meshes (794 / 838 meshes, 0.92 M / 1.46 M vertices) | 30.3 (19%) | 45.0 (26%) |
| Game images (kn5 DDS bytes, 86 / 83 images) | 38.2 (24%) | 34.7 (20%) |
| Game total | 68.5 (43%) | 79.7 (46%) |
| Scene images with the same bytes as a Game image (cholla: scatter tree, shrub, rock, grass, hoarding) | 29.2 | not measured |
| Game meshes' display-only face-corner `UVMap` layer | 3.0 (1.9%) | not measured |

Finding: the Game copy is material (about 45% of the file), but no save-step change keeps the kn5 bytes identical and saves much. Compression is already on. The only save-step-only saving is the 3 MB corner UV layer (Game is hidden, so it is never drawn); not worth a change on its own.

The real saving is sharing: the Game meshes duplicate the generated scene meshes (880 k of the 1.8 M Cholla vertices) and 29 MB of Game images are byte-identical to scene images. Sharing needs the compose and import modules and `game_read`, which this ticket may not touch. Proposed follow-up (not done): realise Game from the scene objects (one mesh datablock, kn5 attributes on it) and point scene materials at the Game images.
