# STBG-2 spike: Godot 4.8 texture streaming on runtime-loaded textures (2026-12-19)

**Question:** does Godot 4.8 texture streaming work on textures loaded at runtime, or only on ones the editor imported?

**Answer:** it works on any `.stex` file, wherever it sits, because streaming belongs to the `StreamedTexture2D` resource, not to the editor. It does not work on an `Image` turned into an `ImageTexture` at runtime. So the `.stbg` package should carry `.stex` files, written by the headless Godot tool (STBG-22), and the player loads them with `StreamedTexture2D.load(path)` or `ResourceLoader.load(path)`.

## Method

Godot 4.8-stable (Linux), Forward+ on lavapipe (software Vulkan, no GPU), one 4096 x 4096 RGB fixture with detail at every scale so each mip differs. A ground quad is shown from 400 m, then 2 m, then 400 m again; each stage waits 300 frames and reads `RenderingServer` texture memory and `TextureStreaming.get_memory_budget_bytes_used()`. Each mode ran in its own process. The fixture and probe are throwaway; the probe is reproduced in outline below.

## Findings

- **Format and API (4.8):** the editor importer `streamed_texture_2d` writes `*.stex` (VRAM-compressed, mipmapped). Classes: `StreamedTexture2D` (`load(path)`, per-texture `min_lod_override`, `max_lod_override`) and the `TextureStreaming` singleton (budget override, `flush_texture_streaming()`). Project settings are under `rendering/textures/streaming/` (`enabled`, `memory_budget_mb`, `memory_budget_enabled`, `max_ops_per_second` 200, `inactivity_decay_rate_ms` 5000, `min_lod`, `max_lod`).
- **No editor needed to make `.stex`:** a project with a `.import` file naming the `streamed_texture_2d` importer, plus `godot --headless --import`, produced the file. That fits the STBG-22 headless tool. Output is BC1 with mips here (11.2 MB for the 4K fixture); the file name carries the format (`.s3tc.stex`), so the tool must write one per target format.
- **Runtime load works:** a copy of the `.stex` outside `res://` loaded by absolute path (`StreamedTexture2D.new().load(...)` and `ResourceLoader.load(...)`) streamed exactly like the imported one.

## Numbers (texture memory is whole-scene; about 15.7 MB of it is not our texture)

| Path | Far (400 m) | Near (2 m) | Streaming budget used (far / near) |
| --- | --- | --- | --- |
| `Image` loaded, mips, uncompressed `ImageTexture` | 101.1 MB | 101.1 MB | n/a |
| `Image` loaded, mips, compressed to BC1 at runtime | 26.4 MB | 26.4 MB | n/a (not streamed) |
| Imported `.stex` (`load("res://...")`) | 15.9 MB | 26.4 MB | 0.2 / 10.7 MB |
| `.stex` outside `res://`, by `StreamedTexture2D.load` or `ResourceLoader` | 15.9 MB | 26.4 MB | 0.2 / 10.7 MB |
| `.stex` with the budget set to 4 MB | 15.9 MB | 18.4 MB | 0.2 / 2.7 MB |

So the streamed texture costs about 0.2 MB while far and 10.7 MB (its full BC1 size) when near, against 10.7 MB all the time for the runtime-compressed one, and 85 MB uncompressed. A 4 MB budget is honoured by dropping the top mips (2.7 MB used).

## Limits of this test

- Software renderer: memory figures are Godot's own counters, not a vendor VRAM reading. Check once on Matt's GPU before relying on exact figures.
- One texture. Eviction after `inactivity_decay_rate_ms` was not seen within the 300-frame stages ("far again" still held 10.7 MB), and many textures competing for one budget were not tested.
- Only the S3TC format was exercised (the headless Linux import). ETC2/ASTC and BPTC output for other targets were not run.
- Compression mode, high-quality mode and normal-map handling were left at importer defaults.

## Recommendation for STBG-22 and STBG-11

1. Package textures as `.stex` in the `.stbg` `textures/` folder (add the extension to the layout rules in `docs/stbg/`), made by the headless import step, never by runtime `Image.compress`.
2. Load with `ResourceLoader.load` (threaded loading can be tried in STBG-11) and set the project's streaming budget from the quality preset (STBG-21).
3. Follow-up spike if wanted: many-texture budget behaviour and eviction timing on a real GPU.

## Probe outline

A `SceneTree` script takes a mode argument (`png_runtime_raw`, `png_runtime`, `imported`, `stex_external`, `stex_loader`), builds a `PlaneMesh` with a `StandardMaterial3D` using the loaded texture, moves a top-down `Camera3D` between 400 m and 2 m, waits 300 frames per stage, and prints `RenderingServer.get_rendering_info(RENDERING_INFO_TEXTURE_MEM_USED)` and `Engine.get_singleton("TextureStreaming").get_memory_budget_bytes_used()`. Run with `VK_ICD_FILENAMES=/opt/lavapipe/lvp_icd.json xvfb-run -a godot --rendering-driver vulkan --path <project> --script res://probe.gd -- <mode> [budget_mb]`, with `textures/streaming/enabled=true` in `project.godot`.
