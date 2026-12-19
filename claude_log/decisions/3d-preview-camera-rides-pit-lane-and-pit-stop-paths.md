# 3D preview: camera rides pit lane and pit stop paths

- **2026-12-19: Camera paths own their samples (1 m polylines built from the editor), not live lookups.** Alternatives: keep calling road_frame_at per frame, or cache inside the session. Why: the pit lane needs a whole scene build per pose and road_frame_at builds the road surface each call; a self-contained path is cheap per frame and is what the .stbg paths table will store (STBG-22), so the player needs no editor.
- **2026-12-19: Sector and corner markers and the look-at-box head turn are left for later.** Alternatives: add them now. Why: P2 is the pit lane view; sector and corner markers need the timing data, and the head turn belongs with the other cameras (P5).
