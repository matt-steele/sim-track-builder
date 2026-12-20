# env-1 Temperate v004
Answers the review's flat green near the track. blender_plus/src/stb_plus/stbg/ground_look.py varies the lawn's terrain colour map with seeded value noise (broad patches plus mottle). Settings: top-level `groundLook` in the intermediate JSON (see preset.json), defaults change nothing. Tests pass (pytest, PYTHONPATH=src).
Reviewer: paste groundLook into the .stb-intermediate.json, run the Blender stage, view. Still open: blurry distant noise, flat sky, hard terrain rectangle edge, 4x4 placeholder textures, tree meshes.
