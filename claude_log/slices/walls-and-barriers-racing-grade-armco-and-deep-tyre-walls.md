# Walls and barriers: racing-grade Armco and deep tyre walls (T-022)

**Done when:** A tyre wall looks like sheet-faced tyre stacks and the Armco like three galvanised ribbed rails on posts every 10 ft, in the export and the 3D preview

**Status:** merged (PRs #557, #566; cut-out mips in the next PR)

## What exists now

Round 2 (Matt's feedback from AC): the Armco kind shows as "Metal barrier" (saved key stays `armco`). It is bare galvanised steel in three ribbed rail sections 0.25 m each, 0.9 m high, with a post and splice plate every 3 m (10 ft); the gap under the rails shows the post (alpha-tested). A tyre wall is 2.0 m thick and 1.2 m high: the sides are black urethane sheet in 2 m panels with bolts, and the top face shows staggered tyres with dark holes. The tyre texture has two bands (sides on top, top face below) and the mesh maps each face into its band (`WallKind::tile_m`, `WallKind::banded`, `wall/mesh.rs`). Textures: `texture/barrier.rs`.

## Follow-ups

- A free-standing tyre wall placed in an older save grows from 0.8 m to 2.0 m thick (centred, so 0.6 m each side), and trees scattered earlier are not cleared again.
- Still to check: how it looks in Formula Libre and AC (tile seams, tyre scale).
