# Export: Godot texture streaming spike (STBG-2) (STBG-2)

**Done when:** claude_log/spikes/STBG-2-texture-streaming.md records, measured on one 4K fixture in Godot 4.8, whether texture streaming works on runtime-loaded textures, the path to use and its VRAM

**Status:** merged (one PR; see the PR for its number)

## What exists now

Docs only: `claude_log/spikes/STBG-2-texture-streaming.md` holds the answer. Streaming works on any `.stex` file loaded at runtime (not on runtime `ImageTexture`); the `.stbg` should carry `.stex` made by the headless import in STBG-22. No code was added.

## Follow-ups

- STBG-22: add `.stex` to the `.stbg` layout and write it headlessly, one file per target format.
- Optional: many-texture eviction and real-GPU VRAM check.
