# env-3 Forest v006
Needs the shader move (common 03371d66, merged here): the viewer could not load res://shaders/foliage_card.gdshader, which is why trees drew as plain slabs; the shader now lives at addons/stbg_runtime/adapter/.
fps (v004 lows 103 to 135 in the Compatibility renderer): tree canopy density 300 to 360 per ha (was 380 to 460), understory 560 (was 700), instance cull 350 m (was 600), shadow distance 80 m. Look unchanged from v005.
Reviewer: re-export, compare fps and silhouettes against v004 and v005.
