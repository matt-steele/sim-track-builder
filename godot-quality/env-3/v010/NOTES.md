# env-3 Forest v010
Aerial fix. Rendered in the cloud (Forward+, lavapipe): the flat grey-green aerial was distance fog. At 500 m up, fog density 0.0016 plus fog_aerial_perspective 0.3 washed out terrain, road and relief; even 0.0008 stayed flat. Now fog density 0.0004, fog_aerial_perspective 0.1: relief hills and the track show from the air. Ground level view is slightly less hazy (check mood; if too clear, raise density and rely on aerial_perspective instead).
Also: common packer rejected look.post.fog_sky_affect ("unknown field") so any package with it failed to pack; fixed in stb-stbg manifest/post.rs (on common, ba6b5b4/6ebc9e0).
Carries v009 data (fewer instances, cull 280, shadow 70). Not yet fps-measured (no GPU here).
