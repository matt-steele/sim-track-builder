# Export: track space for the Godot master scene (STBG-7)

**Done when:** the Blender build gives every road chunk a track-space UV set (along and across in metres) and writes the racing line as samples with position, forward and up taken from the finished road, with tests for both

**Status:** in review (one PR)

## What exists now

- Track-space UVs: `blender_plus/src/stb_plus/build/track_uvs.py`. Each road chunk gets a second UV layer `track_space` (`TRACK_SPACE_UV`): U is metres along the lap (continuous over chunk seams; a closed lap's last chunk ends at the full length), V is signed metres across from the centre column (left positive), unscaled. Added next to the atlas layer in `blender/pipeline.py` `populate`; `verify` fails a reopened file whose chunk lacks it.
- Racing line frames: `build/line_frames.py` (`racing_line_frames`, engine-free). Position is put on the conformed road surface under each racing line sample (nearest the line's own height, so a bridge does not capture it), up is that triangle's normal, forward is the line's direction flattened into the road plane, `s` is distance along the line. A sample off the road keeps its place with a level frame (counted in `LineFrames.missed`); a document with no racing line uses the centre column (`source` says which). The build step `track_space` (`blender/track_space.py`) writes them as the point object `stb_racing_frames` (collection `STB track space`, point attributes `s`, `forward`, `up`, `on_road`, scene frame; object props `stb_source`, `stb_closed`). `BuildPlan.frames` carries them; the later handoff (STBG-9) reads them from the scene.
- Tests: `tests/test_build_track_uvs.py`, `tests/test_build_line_frames.py`, and `tests/blender/test_track_space.py` (pinned headless Blender).

## Follow-ups

- STBG-18 (road heightfield in track space) reads these UVs and frames. The frames are not yet in the edited-scene path (`blender/edited.py` adopt); they are built on a full build only.
- Frames use the document's racing line positions; if Formula Libre physics wants a different sample spacing it is a resample on top of `LineFrames`.
