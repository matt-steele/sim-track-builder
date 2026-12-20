# env-4 (Tropical) v001: baseline

Layout only, no look presets yet (the stbg schema has no vegetation or post-processing knobs for them).
- `tropical_coast.stbtrack`: 16-element closed circuit, 2134 m, 18 default run-off areas, 9 kerbs, elevation swell
  (4 to 18 m), jungle tree bands (broadleaf and shrub only), tropical sky (4.2 N, humid haze).
- `packet/`: Blender packet (contract JSON), built with `stb-export blender`.
- Regenerate: `tools/gen_tropical.py` then the editor-saved `base/` then `tools/build_version.py`.
Please review: how the track reads in the viewer (fps at 5120x1440, views to bookmark), what looks wrong first.
Next (v002): palm/tropical tree species, red-earth verge, lighting.post (ssao, glow, volumetric fog, tonemap).
