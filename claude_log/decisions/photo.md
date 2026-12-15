# Background photo decisions

Reversible choices for the background photo slice (T-015, two-point scale, with the photo itself ported from the web app's TRK-13), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: you can add a background photo under the map, move, turn and scale it with handles or by marking two points a known distance apart, change its opacity, lock or hide it, undo each step, and it saves into `.stbtrack` and reopens in the web app's format.

## Photo 1/3: core placement, two-point scale and saving (2026-12-15)

- **The Godot app had no background photo yet**, so T-015 (two-point scale) starts by porting the web app's (TRK-13): `stb-core::photo` holds the placement maths (corners, move, turn, scale, starting size) and `editor::photo` the document field and edits. Alternative: two-point scale alone, which has nothing to scale.
- **Same save format as the web app:** the placement is the save's `background` field with the web app's names (`assetId`, `centreX`, `centreY`, `rotationRad`, `widthM`, `aspect`, `opacity`, `locked`, `hidden`), in plan metres (x east, y north, turns counter-clockwise); the image is a data URL under the file's `assets`. Asset ids use the web app's FNV-1a formula, so the same photo gets the same id in both apps. Files read the way the web app reads them: non-finite numbers or a non-positive width or shape drop the placement (it stays as an unknown field), opacity is held to 0 to 1.
- **The image is held in an `Arc`, not as JSON in `FileMeta.assets`.** Undo keeps whole document snapshots, so a 3 MB photo kept as JSON would be copied on every edit (up to 100 copies). Now every snapshot shares one copy. Other assets the file carries are still kept as read.
- **Two-point scale keeps the first mark fixed:** you mark two features on the photo and type their real distance; the photo scales about the first mark, so that feature stays where it is and the second lands the real distance away. Alternative: scale about the photo's centre or the marks' midpoint, which moves both features. Marks must be at least 0.5 m apart on the map (`MIN_MARK_GAP_M`) and the result must stay 5 m to 20 km wide (the web app's limits).
- **Lock blocks move, turn and scale (handles and two-point scale) but not opacity or hide**, as in the web app.
- **Replacing the photo starts a fresh placement** sized to cover the track, as the web app's Replace does. A file whose image is missing keeps its placement (nothing is drawn), as in the web app.
- **Limits:** opacity 10% to 100% when edited (the web app's slider), images JPEG, PNG or WebP up to 8 MiB encoded (`MAX_IMAGE_BYTES`, so a file stays under the 16 MiB reader limit), turn drags rounded to 0.1°. The app scales an added photo to at most 2048 px and re-encodes it as JPEG at 85% (`MAX_IMAGE_PX`, `JPEG_QUALITY`, both the web app's numbers).
- **New dependency: `base64` 0.22** in `stb-core` for the data URLs (widely used, MIT/Apache).

## Photo 2/3: the Godot bridge (2026-12-15)

- **The session flips `y` at one boundary:** the map is x east, y south (Godot's canvas) and the photo is stored in plan metres, y north (the web app's); `session/photo.rs` converts every point in and out, nowhere else does.
- **Handle drags are held in the session** (`begin_photo_drag`, `drag_photo_to`, `end_photo_drag`), measured from the placement at the start of the drag as the web app does, so long drags do not pile up rounding error. A photo locked mid-drag refuses the rest of it.
- **Loading or removing a photo ends any drag in progress.** The image's shape comes from the decoded pixel size the app passes in.

## Photo 3/3: the Background photo card and the map (2026-12-15)

- **A Background photo card in the left column, under Track** (the web app keeps it in its track settings): Add or Replace photo, Remove, Show photo, Lock in place, Opacity, Edit on map, and Set scale from two points. Alternative: a toolbar button; the card matches the other whole-track settings.
- **Handles as in the web app:** with Edit on map on, the photo's frame shows with a move handle beside the middle of its right edge, a turn handle at its top-left corner and a scale handle at its bottom-left, each 22 px outside the frame so they never cover the track. Dragging the photo's body does nothing, so a click on the track still selects it.
- **Two-point scale flow:** press Set scale from two points, click the first and second features (A and B are drawn with a line), and the distance box starts at their map distance so you only correct it; Apply scales the photo and leaves marking. A third click starts a new pair. It is disabled while the photo is locked.
- **The photo draws under everything else** (grid lines excepted): under the drivable areas, the road and every overlay, at its opacity.
- **The app prepares a picked photo the web app's way:** lays it on white, scales its longest side to at most 2048 px and re-encodes it as JPEG at 85%, so a 12 MP phone photo becomes a few hundred kB in the `.stbtrack`. The texture is decoded once per image and dropped when the image changes or is removed.
- **The photo picker remembers its folder** (`photo_folder` in the preferences file).
- **Not done:** the 3D preview does not show the photo (tracing is a top-down job); the photo is never exported.
