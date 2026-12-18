# Blend size: Game shares the scene's images and meshes

**Done when:** Game reuses byte-identical scene images and exactly matching scene meshes instead of copies, the .blend shrinks, and the kn5 bytes stay identical

**Tickets:** T-131.

**Stack:** not opened yet.

## What changed

Follow-up to T-131 (`blend-size-measure-the-game-collections-cost.md`).

- `blender/game_images.py`: a Game texture reuses any packed image with the same bytes (scene or earlier kn5); images list the textures they serve under `kn5_textures`; Game-made ones are marked `kn5_game`.
- `blender/game_meshes.py`: a Game mesh node borrows the scene mesh with its name when it holds exactly the kn5 triangles and positions (turned, bit for bit, identity world matrix, one user). The mesh stays in Blender's frame (`kn5_frame = blender`); `game_read` turns it back exactly and reads the material from the Game object's own slot. The scene's look is untouched.
- `clear_game` removes only what Game made and strips kn5 attributes and marks from lent scene data.

| Built on main vs this branch (MB) | Cholla | Larkspur |
| --- | --- | --- |
| `.blend` before | 161.9 | 172.6 |
| `.blend` after | 143.0 (-11.7%) | 157.2 (-8.9%) |
| Scene images serving Game | 36 | 34 |
| Lent scene meshes (vertices) | 335 (343 k) | 320 (243 k) |

Every file of both packages is byte-identical to main's build (cmp), and both reports pass.

## Status

One PR, merges onto main.

## Next

The rest of Game's meshes do not match a scene mesh exactly (different names, such as the road chunks, quads or a different triangle order, or float rounding); sharing those needs the scene modules to build meshes in the kn5's layout, outside this slice's files.
