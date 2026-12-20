# env-1 Temperate v010
Merged overnight/common cleanly (conflict was grass_adapter: I took common's grass shader and removed my grass_blade.gdshader, so v002's grass look block is obsolete).
Look: sun_color warm (1.0, 0.82, 0.62), sky_top (0.20, 0.42, 0.88), sky_horizon (0.72, 0.82, 0.94), ambient 1.1 for the blue-black tree shadows.
fps: instance_cull_m 250, tree band density x0.6 (fewer instances in the dense bands).
Exporter: multilayer detail_scale/detail_magic/detail_normal_scale params now ship and 4x4 helper textures are dropped from material maps (tests pass). Runtime does not use detail_scale yet: next step is a self-contained detail shader in the addon to give the road grain.
