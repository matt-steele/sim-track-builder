# env-4 (Tropical) v002: look settings

Same layout as v001. Adds `scenario.look.post` (see `look.json`): exposure -1.75 EV, AgX tonemap, SSAO, glow,
aerial perspective, volumetric fog, slightly richer contrast and saturation. Needs `overnight/common` (lighting.post),
which this branch has merged. The Godot runtime applies it when the .stbg is opened.
Please review: exposure (too dark or bright?), whether SSAO and volumetric fog are visible and what they cost in fps,
and whether AgX or filmic reads better for a humid jungle.
Known gaps (common to all envs, reported by the reviewer): trees render as white boxes, road and kerbs use a 4x4 placeholder texture.
