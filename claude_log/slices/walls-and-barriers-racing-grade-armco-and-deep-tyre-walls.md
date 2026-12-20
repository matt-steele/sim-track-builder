# Walls and barriers: racing-grade Armco and deep tyre walls (T-022)

**Done when:** Armco draws as three gap-free rails and a tyre wall as four staggered rows of tyres, in the export and the 3D preview

**Status:** merged (this PR)

## What exists now

Armco is a stack of ridged steel rails, 0.25 m each (three at the default 0.75 m), edge to edge with no gap, and no longer alpha-tested. A tyre wall is 2.1 m thick (four rows) and its texture is staggered round tyres with dark holes, so the top and face both read as stacked tyres. Both are textures on the existing box mesh: `texture/barrier.rs`, `WallKind::thickness_m` in `wall/spec.rs`, `scene/wall.rs`.

## Follow-ups

- A free-standing tyre wall placed in an older save grows from 0.8 m to 2.1 m thick (centred, so 0.65 m each side), and trees scattered earlier are not cleared again.
- Still to check: how it looks in Formula Libre and AC (tile seams, tyre scale).
