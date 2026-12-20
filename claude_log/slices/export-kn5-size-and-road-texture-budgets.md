# Export: kn5 size and road texture budgets (TP-112)

**Done when:** The budget report has a kn5 size row and a road-texture budget, and the road macro normal is named for what it holds

**Status:** merged (PR #547)

## What exists now

The budget report (`blender_plus/src/stb_plus/budgets/`) has two more rows, `kn5Bytes` (written size of
every kn5) and `roadTextureBytes` (the road's AO, macro normal and maps textures, `ROAD_WEAR_TEXTURES`), from
the preset budgets `kn5MiB` and `roadTextureMiB` (Low 192/8, Medium 256/24, High 384/64). `kn5_cost` writes each
kn5 to count it; `package_cost` takes the size from the bytes the export already wrote. `polish_flat_nm.dds` is now `polish_road_macro_nm.dds`.

## Follow-ups

- Cut the kn5 size when over budget (scatter vertex sharing, per T-71): the reducer does not target it yet.
- Re-measure with terrain and the Blender bake; NFR-8 still open.
