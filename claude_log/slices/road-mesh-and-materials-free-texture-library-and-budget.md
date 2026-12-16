# Road mesh and materials: free texture library and budget (T-200, T-201)

**Done when:** an export's road, grass, gravel and sand detail textures come from a bundled CC0 library with a licence record for every file, and an export's textures stay within a size budget that stb-validate checks

**Status:** in progress (PR stack of two)

## What exists now

- **Size budget (PR 1, T-201):** `stb-core::export::budget` works out an export's texture
  bytes from the formats and sides alone (`texture_bytes`, `dds_file_size`) and `fit_side`
  halves a too-big side until it fits. `ExportSpec::texture_budget_bytes` (default 40 MiB,
  `DEFAULT_TEXTURE_BUDGET_BYTES`) is applied in `checked_side`, so every export path obeys
  it: a 4,096 px request becomes 1,024 px. `stb-validate`'s `textures` check warns when a
  model's textures pass the default budget.

## Follow-ups

- No setting in the app for the budget yet (the CLI and `ExportSpec` have it).
