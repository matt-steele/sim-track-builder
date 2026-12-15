# Replay cameras (T-040, EXP-9)

Choices made on 2026-12-15 while building the slice (Cameras 1/3 to 3/3), for Matt's review.

| Date | Choice | Alternatives | Why |
|---|---|---|---|
| 2026-12-15 | Every export writes one set, `data/cameras.ini`, named "Tv 1", with fixed cameras only. | Also write Mugello's other sets (`cameras_1..4`, `cameras_start`); camera splines. | One set is what AC needs for TV replays; the others are variations that need design input. Splines need the `.csv` animation files, which are not understood yet. |
| 2026-12-15 | The lap is cut into equal spans, one camera per span: one camera per 250 m, at least 4 and at most 24 (`CameraPlan`). | Cameras only at corners; one per element. | Equal spans guarantee every part of the lap is covered with no gaps, on any layout. Corner-aware placement can come later. |
| 2026-12-15 | A camera stands 30% into its span and aims at the road 70% in, 12 m beyond the road's edge and 6 m up, 30 degrees wide, alternating left and right. | Aim at the span's middle; stand on the inside of the corner. | The car approaches, passes and leaves while the replay uses the camera. Alternating sides gives variety. Every number is a field of `CameraPlan`. |
| 2026-12-15 | Cameras are not checked against walls, kerbs or buildings. | Nudge cameras out of walls. | Walls sit by the road's edge (default gap well under 12 m) so cameras are normally beyond them. Revisit once the trackside library exists. |
| 2026-12-15 | `stb-validate` checks every `data/cameras*.ini`: header count equals the `[CAMERA_n]` sections, zoom positive, in/out points ordered inside 0 to 1 (errors). Mugello passes. | Warnings only. | A wrong count or range makes AC drop or misuse cameras. |
| 2026-12-15 | `crew.ini`, `lighting.ini`, `audio_sources.ini` and `AC_POBJECT`/`AC_AUDIO` dummies from the T-040 description are left for a follow-up. | Do them in this slice. | They are separate files with their own editor controls (sun angles, crew side); this slice is the cameras. |
