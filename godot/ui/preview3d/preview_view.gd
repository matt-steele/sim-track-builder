## The 3D preview (T-054 spike, groundwork for VIZ-7 and the elevation mode):
## the road and the ground round it, drawn from the Rust core's meshes, with an
## orbit camera. The ground always meets the road and holds no edit of its own: it is
## reshaped only through saved, undoable terrain points (T-181). Navigation matches the map (see orbit_controls.gd), and F frames the track.
##
## Look (T-057): the road, ground and areas are drawn with our own track shaders
## (godot/shaders/), from the same AC materials and textures the export writes,
## under the track sky shader, so the preview shows what Formula Libre will draw.
##
## Elevation mode (T-018): with `elevation_editing` on, each elevation point shows
## edge knobs and a slide arrow (elevation_knobs.gd). Dragging one edits the track
## live, redrawing only the ground tiles that changed; `elevation_edited` fires when
## the drag ends. With `elevation_adding` on, a click on the road adds a point.
##
## Drivable areas (ground model G 5/5): the ground under every area is always drawn
## in its surface's colours (area_layer.gd). With `runoff_editing` on, each boundary
## point has a knob; dragging it raises or lowers the point live, and `runoff_edited`
## fires when the drag ends.
##
## Kerbs (T-020): the kerbs are drawn as the export builds them, in the kerb track
## shader material, with the road cut away under them; on an open layout they stop
## at the road's ends.
##
## Pit lane (T-132): the lane's road is drawn as the export builds it, in the road material.
##
## Sky and light (T-SKY): the sun, sky, clouds, ambient light, haze and tone come from
## the track's place, date, time and weather (sky_layer.gd, sky_rig.gd); the Sky button
## opens the card that sets them. `sky_edited` fires when the track's settings change.
##
## Walls (T-022): every wall that fits is drawn as the export builds it, in its kind's
## wall material, standing on the ground shown here.
##
## Land terrain points (T-178): with `terrain_editing` on, each point shows as a pin
## (land_markers.gd) and clicks belong to the points: a
## click picks a pin (or the point nearest the ground clicked), and with `terrain_adding`
## on it adds a point there. Both go through the Land terrain card, so they can be undone.
extends SubViewportContainer

## The track's sky settings were edited from the Sky card.
signal sky_edited
## The driver's-eye view started (true) or ended (false), so the view column's wheel
## button can follow it.
signal drive_changed(driving: bool)
## An elevation point's knob or arrow was pressed.
signal elevation_picked(id: String)
## A drag changed an elevation point; the editor should refresh and save.
signal elevation_edited
## A click on the road added elevation point `id`.
signal elevation_added(id: String)
## A drivable area point's knob was pressed; `id` is its handle id.
signal runoff_picked(id: String)
## A drag changed a drivable area point's height; the editor should refresh and save.
signal runoff_edited
## A click on the ground while adding terrain points; `at` is the map position.
signal terrain_tapped(at: Vector2)
## A terrain point's pin, or the ground near it, was clicked.
signal terrain_point_picked(id: String)
## A placed structure was pressed in the view (T-251).
signal structure_picked(id: String)
## A placed structure was dragged to map position `at`.
signal structure_moved(id: String, at: Vector2)
## The ground was clicked at map position `at` while a structure is being added.
signal structure_tapped(at: Vector2)

const OrbitCamera := preload("res://ui/preview3d/orbit_camera.gd")
const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")
const OrbitControls := preload("res://ui/preview3d/orbit_controls.gd")
const ElevationKnobs := preload("res://ui/preview3d/elevation_knobs.gd")
const AreaLayer := preload("res://ui/preview3d/area_layer.gd")
const TrackMaterials := preload("res://ui/preview3d/track_materials.gd")
const Relief := preload("res://ui/preview3d/relief.gd")
const PreviewOptions := preload("res://ui/preview3d/preview_options.gd")
const LandMarkers := preload("res://ui/preview3d/land_markers.gd")
const FieldOverlay := preload("res://ui/preview3d/field_overlay.gd")
const StructureTool := preload("res://ui/preview3d/structure_tool.gd")
const TreeLayer := preload("res://ui/preview3d/tree_layer.gd")
const DriveMode := preload("res://ui/preview3d/drive_mode.gd")
const SkyLayer := preload("res://ui/preview3d/sky_layer.gd")
const SKY_SHADER := preload("res://shaders/track_sky.gdshader")

## Colour of the controls hint.
const HINT := Color(1, 1, 1, 0.45)
## The driver's-eye view's near clip plane, metres, and the field of view the orbit view uses.
const DRIVE_NEAR_M := 0.3
const ORBIT_FOV_DEG := 75.0
## Camera clip planes, metres. A 1 m near plane keeps enough depth precision
## that the road never flickers through the ground just under it.
const CAMERA_NEAR_M := 1.0
const CAMERA_FAR_M := 30000.0
## The controls hint in the corner: text, font size and inset, pixels.
const HINT_TEXT := "Drag or two-finger scroll: pan · Pinch or wheel: zoom toward the cursor · Option/Alt+drag, right-drag or Shift+scroll: turn · F: frame"
const HINT_ELEVATION_TEXT := "Drag a knob: raise or lower that edge · Drag the arrow: slide the point · Add point, then click the road: add one · Drag elsewhere: pan · Option/Alt+drag or right-drag: turn · F: frame"
const HINT_TERRAIN_TEXT := "Click a pin: select that point · Add point, then click the ground: add one · Drag: pan · Option/Alt+drag or right-drag: turn · F: frame"
const HINT_STRUCTURE_TEXT := "Click a structure: select it · Drag it: move it over the ground · Add structure, then click the ground: place one · Drag elsewhere: pan · Option/Alt+drag or right-drag: turn · F: frame"
## How near the clicked ground a terrain point must be to be picked, metres.
const TERRAIN_PICK_M := 6.0
const HINT_RUNOFF_TEXT := "Drag a knob: raise or lower that boundary point · Drag elsewhere: pan · Option/Alt+drag or right-drag: turn · F: frame"
const HINT_DRIVE_TEXT := "Driver's-eye view along the racing line · Space: play or pause · Up/Right: forward · Down/Left: back · Shift: bigger steps · Drag: look around · C: look ahead · Wheel or [ ]: speed · Esc or the wheel button: exit"
const HINT_FONT_PX := 12
const HINT_INSET_PX := 8.0

var preview := TerrainPreview.new()
var orbit: RefCounted = OrbitCamera.new()
var controls: RefCounted = OrbitControls.new(orbit)
var knobs: Node3D = ElevationKnobs.new()
var areas: Node3D = AreaLayer.new()
var land_markers: Node3D = LandMarkers.new()
## The terrain field overlay (wetness or sun), hidden until chosen in the options row.
var field_overlay: MeshInstance3D = FieldOverlay.new()
var viewport := SubViewport.new()
var camera := Camera3D.new()
## One MeshInstance3D per terrain tile, row by row, and the road strip.
var tiles: Array[MeshInstance3D] = []
var road := MeshInstance3D.new()
## One MeshInstance3D per kerb mesh, under their own node.
var kerbs: Array[MeshInstance3D] = []
var _kerb_root := Node3D.new()
## One MeshInstance3D per wall mesh, under their own node.
var walls: Array[MeshInstance3D] = []
var _wall_root := Node3D.new()
## The trees (T-043), one MultiMesh per species.
var trees: Node3D = TreeLayer.new()
## The pit lane's road, drawn with the road material; empty with no pit lane.
var pit_lane := MeshInstance3D.new()
## One MeshInstance3D per pit paint mesh (T-136), under the pit lane's own node.
var pit_paint: Array[MeshInstance3D] = []
var _pit_paint_root := Node3D.new()
var _terrain_root := Node3D.new()
## Holds everything drawn from the track, so the height exaggeration can stretch it
## while the camera, sun and sky stay put. Rays are mapped back with `_ray_*`.
var world := Node3D.new()
## The relief overlay, its switch and the ground material copy that chains it.
var relief: RefCounted = Relief.new()
var relief_on: bool = Relief.DEFAULT_RELIEF
var options := PreviewOptions.new()
## The driver's-eye camera mode (T-045): active while the user drives the racing line.
var drive: RefCounted = DriveMode.new()
## The sky and light: the Sky card and the rig that lights the scene.
var sky: RefCounted = SkyLayer.new()
var sun := DirectionalLight3D.new()

var _land_material: Material
## Track shader materials, shared by every preview so their textures are made once
## per run (at most one per surface texture, so memory stays bounded).
static var _shared_materials: RefCounted
var track_materials: RefCounted = shared_materials()
## The road's wear (T-175), painted on a worker after each edit; `_process` shows it.
var wear := RoadWear.new()
var _hint := Label.new()
## The track to show, and whether it changed since it was last drawn.
var _session: TrackSession
var _dirty := false
## Elevation mode: points shown and draggable, the next road click adds one, and the selection.
var elevation_editing := false:
	set = set_elevation_editing
var elevation_adding := false
var elevation_selected := "":
	set = set_elevation_selected
## Whether an elevation point is being dragged, and whether the drag changed it.
var _elevation_dragging := false
var _elevation_moved := false
## Drivable areas: knobs shown and draggable, and the selected point's handle id.
var runoff_editing := false:
	set = set_runoff_editing
var runoff_selected := "":
	set = set_runoff_selected
## Whether an area point is being dragged, and whether the drag changed it.
var _runoff_dragging := false
var _runoff_moved := false
## Placing and moving structures by clicking (T-251): the tool holds the editing and adding
## flags the editor sets (`structure_tool.editing`, `.adding`) and reports what was done.
var structure_tool: RefCounted = StructureTool.new()
## Land terrain point editing (see the header).
var terrain_editing := false:
	set = set_terrain_editing
var terrain_adding := false
var terrain_selected := "":
	set = set_terrain_selected


func _init() -> void:
	# Fit the ground to the road on a worker after an edit (T-183); _process shows it.
	preview.set_background(true)
	stretch = true
	focus_mode = Control.FOCUS_ALL
	add_child(viewport)
	viewport.own_world_3d = true
	var environment := _environment()
	viewport.add_child(environment)
	viewport.add_child(sun)
	sky.attach(environment.environment, sun)
	sky.edited.connect(sky_edited.emit)
	camera.near = CAMERA_NEAR_M
	camera.far = CAMERA_FAR_M
	viewport.add_child(camera)
	viewport.add_child(world)
	world.add_child(_terrain_root)
	road.material_override = track_materials.for_part(TrackShaders.road_part())
	areas.track_materials = track_materials
	world.add_child(road)
	pit_lane.material_override = track_materials.for_part(TrackShaders.road_part())
	world.add_child(pit_lane)
	world.add_child(_pit_paint_root)
	world.add_child(_kerb_root)
	world.add_child(_wall_root)
	trees.track_materials = track_materials
	world.add_child(trees)
	knobs.visible = false
	world.add_child(knobs)
	world.add_child(areas)
	world.add_child(field_overlay)
	world.add_child(land_markers)
	structure_tool.picked.connect(structure_picked.emit)
	structure_tool.moved.connect(structure_moved.emit)
	structure_tool.tapped.connect(structure_tapped.emit)
	_hint.text = HINT_TEXT
	_hint.add_theme_font_size_override("font_size", HINT_FONT_PX)
	_hint.add_theme_color_override("font_color", HINT)
	_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_hint.set_anchors_preset(Control.PRESET_TOP_WIDE)
	_hint.offset_left = HINT_INSET_PX
	_hint.offset_top = HINT_INSET_PX
	_hint.offset_right = -HINT_INSET_PX
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_hint)
	options.relief_changed.connect(set_relief)
	options.exaggeration_changed.connect(set_exaggeration)
	options.field_overlay_changed.connect(set_field_overlay)
	controls.ground_at = _ground_under
	add_child(options)
	_add_sky_card()
	add_child(drive.bar)
	drive.exited.connect(_on_drive_exited)
	_apply_camera()


## The track materials every preview shares, made on first use.
static func shared_materials() -> RefCounted:
	if _shared_materials == null:
		_shared_materials = TrackMaterials.new()
	return _shared_materials


## Adds the Sky card (a floating card, hidden until the Sky button is switched on). The
## card's close button switches the button off again.
func _add_sky_card() -> void:
	var card: Control = sky.panel
	add_child(card)
	options.sky_toggled.connect(card.show_card)
	card.close_pressed.connect(func() -> void:
		options.sky_button.set_pressed_no_signal(false)
		card.show_card(false))


## The track sky shader behind the scene; the sky's light (sun, ambient, haze) is set by `sky`.
func _environment() -> WorldEnvironment:
	var env := Environment.new()
	var sky_material := ShaderMaterial.new()
	sky_material.shader = SKY_SHADER
	env.background_mode = Environment.BG_SKY
	env.sky = Sky.new()
	env.sky.sky_material = sky_material
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	var world := WorldEnvironment.new()
	world.environment = env
	return world


## Remembers the track; it is drawn now if the preview is showing, else when it is next shown.
func show_session(session: TrackSession) -> void:
	_session = session
	sky.show_session(session)
	_dirty = true
	if is_visible_in_tree():
		rebuild()


func _notification(what: int) -> void:
	if what == NOTIFICATION_VISIBILITY_CHANGED and is_visible_in_tree() and _dirty:
		rebuild()


## Rebuilds the ground and road from the track. Returns "" or the reason it failed.
func rebuild() -> String:
	if _session == null:
		return "no track"
	var first := tiles.is_empty()
	var error: String = preview.set_track(_session)
	_dirty = false
	if error != "":
		return error
	# The land's ground material (T-216) changes no mesh, only the textures.
	if track_materials.set_ground(_session.ground_look()):
		_refresh_ground_material()
	_sync_tiles()
	road.mesh = MeshBuilder.array_mesh(preview.road_mesh())
	wear.request(_session, track_materials.texture_side)
	sync_kerbs()
	sync_pit_lane()
	sync_pit_paint()
	sync_walls()
	trees.sync(preview)
	_sync_knobs()
	_sync_areas()
	field_overlay.show_kind(_session, field_overlay.kind)
	_sync_land_markers()
	_refresh_drive()
	if first:
		frame()
	return ""


## Redraws the ground after `set_track`: only the tiles the core says changed when the
## tile grid is the one already drawn, else every tile (T-162).
func _sync_tiles() -> void:
	if tiles.size() != preview.tile_columns() * preview.tile_rows():
		_rebuild_tiles()
		return
	for index in preview.changed_tiles():
		update_tile(index)


## Makes one MeshInstance3D per tile (reusing the ones already there) and fills them.
func _rebuild_tiles() -> void:
	var count: int = preview.tile_columns() * preview.tile_rows()
	while tiles.size() > count:
		tiles.pop_back().queue_free()
	while tiles.size() < count:
		var tile := MeshInstance3D.new()
		tile.material_override = _ground_material()
		_terrain_root.add_child(tile)
		tiles.append(tile)
	for i in count:
		update_tile(i)


## Redraws the kerbs from the core, reusing the mesh instances already there.
func sync_kerbs() -> void:
	var list: Array = preview.kerb_meshes()
	while kerbs.size() > list.size():
		kerbs.pop_back().queue_free()
	while kerbs.size() < list.size():
		var instance := MeshInstance3D.new()
		instance.material_override = track_materials.for_part(TrackShaders.kerb_part())
		_kerb_root.add_child(instance)
		kerbs.append(instance)
	for i in list.size():
		kerbs[i].mesh = MeshBuilder.array_mesh(list[i])
	# The colour patterns of the kerbs are in the texture the kerb material draws with.
	track_materials.set_kerb_texture(preview.kerb_texture(track_materials.texture_side) if not list.is_empty() else {})


## Redraws the pit lane's road from the core; no mesh (hidden) when there is no lane.
func sync_pit_lane() -> void:
	var arrays: Dictionary = preview.pit_mesh()
	pit_lane.mesh = null if arrays.is_empty() else MeshBuilder.array_mesh(arrays)


## Redraws the pit lane's paint (lane lines and box outlines) from the core, reusing the
## mesh instances already there; each takes the material of its colour.
func sync_pit_paint() -> void:
	var list: Array = preview.pit_paint_meshes()
	while pit_paint.size() > list.size():
		pit_paint.pop_back().queue_free()
	while pit_paint.size() < list.size():
		var instance := MeshInstance3D.new()
		_pit_paint_root.add_child(instance)
		pit_paint.append(instance)
	for i in list.size():
		pit_paint[i].material_override = track_materials.for_part(list[i]["part"])
		pit_paint[i].mesh = MeshBuilder.array_mesh(list[i])


## Redraws the walls from the core, reusing the mesh instances already there; each
## takes the material of its wall kind.
func sync_walls() -> void:
	var list: Array = preview.wall_meshes()
	while walls.size() > list.size():
		walls.pop_back().queue_free()
	while walls.size() < list.size():
		var instance := MeshInstance3D.new()
		_wall_root.add_child(instance)
		walls.append(instance)
	for i in list.size():
		walls[i].material_override = track_materials.for_part(list[i]["part"])
		walls[i].mesh = MeshBuilder.array_mesh(list[i])


## Refills tile `index` from the core.
func update_tile(index: int) -> void:
	if index >= 0 and index < tiles.size():
		tiles[index].mesh = MeshBuilder.array_mesh(preview.tile_mesh(index))


## Centres the camera on the track: the road and the drivable areas, not the whole
## ground square (which is far bigger and left the road a thin line). Falls back to the
## ground when there is no road yet. The box is stretched by the height exaggeration.
func frame() -> void:
	var box := AABB()
	var first := true
	var parts: Array[MeshInstance3D] = [road]
	parts.append_array(areas._meshes)
	if road.mesh == null:
		parts.append_array(tiles)
	for instance in parts:
		if instance.mesh == null:
			continue
		box = instance.get_aabb() if first else box.merge(instance.get_aabb())
		first = false
	if not first:
		orbit.frame(world.transform * box)
		_apply_camera()


## Switches the relief overlay (hillshade, tint, contours) on the ground on or off.
func set_relief(on: bool) -> void:
	relief_on = on
	_refresh_ground_material()


## Gives every ground tile a fresh copy of the land material. The tiles draw a copy (it may
## carry the relief overlay), so a change to the shared material (the ground material,
## the site photo) reaches them only through this.
func _refresh_ground_material() -> void:
	_land_material = null
	for tile in tiles:
		tile.material_override = _ground_material()


## Shows terrain field overlay `kind` (a name from TrackSession.terrain_field_kinds(), or "" for
## none) over the ground. Returns "" or the reason it could not be drawn.
func set_field_overlay(kind: String) -> String:
	return field_overlay.show_kind(_session, kind)


## Stretches heights by `factor` (1 is true height) for a clearer look at hills; the
## track data and the export are untouched, and the camera reframes to the taller scene.
func set_exaggeration(factor: float) -> void:
	world.scale = Vector3(1.0, maxf(factor, 1.0), 1.0)
	frame()


## The ground material: the shared land material with the relief overlay chained on when it is on.
func _ground_material() -> Material:
	if _land_material == null:
		_land_material = relief.ground_material(track_materials.for_part(TrackShaders.land_part()), relief_on)
	return _land_material


## The camera's position and a mouse ray's origin and direction in the track's own
## (unstretched) space, so picking and knob sizes are right under any height exaggeration.
func _eye() -> Vector3:
	return world.transform.affine_inverse() * camera.transform.origin


func _ray_origin(pixel: Vector2) -> Vector3:
	return world.transform.affine_inverse() * camera.project_ray_origin(pixel)


func _ray_direction(pixel: Vector2) -> Vector3:
	return (world.transform.basis.inverse() * camera.project_ray_normal(pixel)).normalized()


## The ground point under `pixel` for zooming toward the cursor, in the viewport's space
## (where the orbit camera lives); null over the sky.
func _ground_under(pixel: Vector2) -> Variant:
	return orbit.plane_hit(camera.project_ray_origin(pixel), camera.project_ray_normal(pixel))


## Starts the driver's-eye view along the racing line (T-045). Does nothing when the track
## has no line. The knobs hide, since there is nothing to edit from the road.
func start_drive() -> void:
	if _session == null or not drive.start(_session):
		return
	camera.fov = drive.camera.FIELD_OF_VIEW_DEG
	camera.near = DRIVE_NEAR_M
	options.visible = false
	drive_changed.emit(true)
	_sync_hint()
	grab_focus()
	_apply_camera()


## Back to the orbit camera after the driver's-eye view ends.
func _on_drive_exited() -> void:
	camera.fov = ORBIT_FOV_DEG
	camera.near = CAMERA_NEAR_M
	options.visible = true
	drive_changed.emit(false)
	_sync_hint()
	_apply_camera()


## Moves the driver's camera on while it plays.
func _process(delta: float) -> void:
	if drive.tick(delta):
		_apply_camera()
	if preview.poll_ground():
		_show_new_ground()
	if wear.poll():
		_show_wear()


## Waits for the ground being fitted on the worker, if any, and draws it, and the
## road's wear (T-175). For screenshots and tests, which need the settled ground;
## the editor itself polls.
func finish_ground() -> void:
	if preview.finish_ground():
		_show_new_ground()
	if wear.finish():
		_show_wear()


## Draws the road's wear (T-175) and the land's site photo (T-218) the worker made.
func _show_wear() -> void:
	track_materials.set_road_macro(wear.image_rgba())
	track_materials.set_land_macro(wear.land_rgba())
	_refresh_ground_material()


## Draws ground fitted on the worker (T-183): the tiles it changed, and the walls and
## terrain pins, which stand on the ground.
func _show_new_ground() -> void:
	for index in preview.changed_tiles():
		update_tile(index)
	sync_walls()
	trees.sync(preview)
	_sync_land_markers()


## Moves the Camera3D to the orbit camera's pose, or the driver's eyes while driving, and
## resizes the knobs and pins to match.
func _apply_camera() -> void:
	var driven: Variant = drive.camera_transform(world.transform) if drive.active else null
	camera.transform = driven if driven != null else orbit.transform()
	knobs.rescale(_eye())
	areas.rescale(_eye())
	land_markers.rescale(_eye())


## Turns elevation mode on or off: the knobs show, and the hint says what to do.
func set_elevation_editing(on: bool) -> void:
	# The editor passes this on every refresh; an unchanged value has nothing to redraw.
	if on == elevation_editing:
		return
	elevation_editing = on
	knobs.visible = on
	_sync_hint()
	if not on:
		elevation_adding = false
	_sync_knobs()


## Turns drivable area editing on or off: the point knobs show, and the hint says what to do.
func set_runoff_editing(on: bool) -> void:
	# The editor passes this on every refresh; an unchanged value has nothing to redraw.
	if on == runoff_editing:
		return
	runoff_editing = on
	_sync_hint()
	_sync_area_knobs()


## Highlights drivable area point `id` (empty for none).
func set_runoff_selected(id: String) -> void:
	if id == runoff_selected:
		return
	runoff_selected = id
	_sync_area_knobs()


## Turns terrain point editing on or off: the pins show, and the hint says what to do.
func set_terrain_editing(on: bool) -> void:
	# The editor passes this on every refresh; an unchanged value has nothing to redraw.
	if on == terrain_editing:
		return
	terrain_editing = on
	if not on:
		terrain_adding = false
	_sync_hint()
	_sync_land_markers()


## Turns structure editing and adding on or off (T-251); the hint follows editing.
func set_structure_editing(editing: bool, adding: bool) -> void:
	structure_tool.adding = adding
	# The editor passes this on every refresh; an unchanged editing state has no hint to redraw.
	if editing == structure_tool.editing:
		return
	structure_tool.editing = editing
	_sync_hint()


## Highlights terrain point `id` (empty for none).
func set_terrain_selected(id: String) -> void:
	if id == terrain_selected:
		return
	terrain_selected = id
	_sync_land_markers()


## Redraws the terrain point pins from the track while point editing is on, else hides them.
func _sync_land_markers() -> void:
	if _session == null or not terrain_editing:
		land_markers.clear()
		return
	land_markers.show_points(_session.land_points(), preview.ground_height, terrain_selected, _eye())


## The hint for the mode: elevation, drivable areas, terrain points, else the orbit view's.
func _sync_hint() -> void:
	if drive.active:
		_hint.text = HINT_DRIVE_TEXT
	elif elevation_editing:
		_hint.text = HINT_ELEVATION_TEXT
	elif runoff_editing:
		_hint.text = HINT_RUNOFF_TEXT
	elif terrain_editing:
		_hint.text = HINT_TERRAIN_TEXT
	elif structure_tool.editing:
		_hint.text = HINT_STRUCTURE_TEXT
	else:
		_hint.text = HINT_TEXT


## Redraws the areas' ground, and their knobs while area editing is on.
func _sync_areas() -> void:
	if _session == null:
		return
	areas.show_ground(_session)
	_sync_area_knobs()


## Redraws only the areas' knobs (shown while area editing is on) and their selection.
## The ground under the areas depends on the track alone, never on the editing state
## or the selection, so it is left as it is: solving it is the costly part on a track
## with many areas. A hidden preview only notes that it is out of date; `rebuild`
## redraws everything when it is next shown.
func _sync_area_knobs() -> void:
	if _session == null:
		return
	if not is_visible_in_tree():
		_dirty = true
		return
	areas.selected = runoff_selected
	areas.show_knobs(_session.runoff_knobs() if runoff_editing else [], _eye())


## Highlights elevation point `id` (empty for none).
func set_elevation_selected(id: String) -> void:
	if id == elevation_selected:
		return
	elevation_selected = id
	_sync_knobs()


## Redraws the elevation points from the track, while elevation mode is on.
func _sync_knobs() -> void:
	if _session == null or not elevation_editing:
		return
	# A hidden preview draws nothing now; `rebuild` redraws the points when it is next shown.
	if not is_visible_in_tree():
		_dirty = true
		return
	knobs.selected = elevation_selected
	knobs.show_points(_session.elevation_points(), _eye())


## Redraws after a live edit: only the ground tiles that changed, the road and the knobs.
func update_track() -> void:
	if _session == null:
		return
	for index in preview.update_track(_session):
		update_tile(index)
	road.mesh = MeshBuilder.array_mesh(preview.road_mesh())
	wear.request(_session, track_materials.texture_side)
	sync_kerbs()
	sync_pit_lane()
	sync_pit_paint()
	sync_walls()
	trees.sync(preview)
	_sync_knobs()
	_sync_areas()
	_sync_land_markers()
	_refresh_drive()


## Follows an edited track in the driver's-eye view: the line may be longer or gone.
func _refresh_drive() -> void:
	if drive.active:
		drive.refresh(_session)
		_apply_camera()


func _gui_input(event: InputEvent) -> void:
	if handle_input(event):
		accept_event()


## Routes one input event; returns true if it was used.
func handle_input(event: InputEvent) -> bool:
	if drive.active:
		var used_by_drive: bool = drive.handle_input(event)
		if used_by_drive:
			_apply_camera()
		return used_by_drive
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		return _on_left(event.pressed, event.position)
	if event is InputEventMouseMotion and _elevation_dragging:
		return _drag_elevation(event.position)
	if event is InputEventMouseMotion and _runoff_dragging:
		return _drag_runoff(event.position)
	if event is InputEventMouseMotion and structure_tool.dragging():
		return structure_tool.drag(_ground_hit_at(event.position))
	if event is InputEventKey:
		if event.pressed and event.keycode == KEY_F:
			frame()
			return true
		return false
	var used: bool = controls.gesture(event)
	if event is InputEventMouseButton:
		used = controls.button(event)
	elif event is InputEventMouseMotion:
		used = controls.motion(event)
	if used:
		_apply_camera()
	return used


## Routes a left press or release to the tool being edited; with none, the press pans
## if dragged and a plain click does nothing.
func _on_left(pressed: bool, pixel: Vector2) -> bool:
	var origin := _ray_origin(pixel)
	var direction := _ray_direction(pixel)
	# While areas are edited, every left press and release belongs to them: a knob drags,
	# bare ground pans (T-131).
	if runoff_editing or _runoff_dragging:
		return _on_left_runoff(pressed, pixel, origin, direction)
	if elevation_editing:
		return _on_left_elevation(pressed, pixel, origin, direction)
	# Terrain points own every click while they are edited (T-178).
	if terrain_editing:
		return _on_left_terrain(pressed, pixel, origin, direction)
	# Structures: a press on one grabs it, bare ground pans, and a click adds while adding (T-251).
	if structure_tool.editing or structure_tool.dragging():
		return _on_left_structure(pressed, pixel, origin, direction)
	# No tool: the press only starts a pan, which the camera controls decide on release.
	controls.left(pressed, pixel)
	return true


## Structure editing's left button: a press on a structure grabs it (else starts a press that
## pans if dragged); a release ends the drag, or adds a structure where the ground was clicked.
func _on_left_structure(pressed: bool, pixel: Vector2, origin: Vector3, direction: Vector3) -> bool:
	if _session == null:
		return false
	if pressed:
		var ground: Dictionary = preview.ground_hit(origin, direction)
		var grabbed: bool = structure_tool.press(_session.structures(), preview.ground_height, ground, origin, direction)
		controls.left(not grabbed, pixel)
		return true
	var was_click: bool = not structure_tool.dragging() and not controls.left_dragged()
	controls.left(false, pixel)
	structure_tool.release()
	if was_click:
		structure_tool.click(preview.ground_hit(origin, direction))
	return true


## The preview's ground hit under screen `pixel`, in the track's own space.
func _ground_hit_at(pixel: Vector2) -> Dictionary:
	return preview.ground_hit(_ray_origin(pixel), _ray_direction(pixel))


## Elevation mode's left button: a press on a knob or arrow grabs it (else starts a
## press that pans if dragged); a release ends the drag, or adds a point where the
## road was clicked while adding.
func _on_left_elevation(pressed: bool, pixel: Vector2, origin: Vector3, direction: Vector3) -> bool:
	if _session == null:
		return false
	if pressed:
		var part: Dictionary = knobs.part_at(origin, direction)
		if not part.is_empty():
			_elevation_dragging = _session.grab_elevation(part["id"], part["part"], origin, direction) == ""
			elevation_picked.emit(part["id"])
		controls.left(not _elevation_dragging, pixel)
		return true
	var was_click: bool = not _elevation_dragging and not controls.left_dragged()
	controls.left(false, pixel)
	if _elevation_dragging:
		_elevation_dragging = false
		_session.end_elevation_drag()
		if _elevation_moved:
			_elevation_moved = false
			elevation_edited.emit()
		return true
	if was_click and elevation_adding:
		_add_elevation(origin, direction)
	return true


## Adds an elevation point where the mouse ray meets the road; returns its id, or "" off the road.
func _add_elevation(origin: Vector3, direction: Vector3) -> String:
	var hit: Dictionary = _session.road_hit(origin, direction)
	if not hit["hit"]:
		return ""
	var id: String = _session.add_elevation_at(hit["at"])
	if id != "":
		elevation_added.emit(id)
	return id


## Drags the grabbed elevation point to follow the mouse at `pixel`, redrawing live.
func _drag_elevation(pixel: Vector2) -> bool:
	if _session.drag_elevation(_ray_origin(pixel), _ray_direction(pixel)):
		_elevation_moved = true
		update_track()
	return true


## Drivable area editing's left button: a press on a knob grabs it (or, looking straight
## down its stalk, starts a press that pans); a release ends the drag.
func _on_left_runoff(pressed: bool, pixel: Vector2, origin: Vector3, direction: Vector3) -> bool:
	if pressed:
		var id: String = areas.knob_at(origin, direction)
		_runoff_dragging = _session.grab_runoff(id, origin, direction) == ""
		if id != "":
			runoff_picked.emit(id)
		controls.left(not _runoff_dragging, pixel)
		return true
	controls.left(false, pixel)
	_runoff_dragging = false
	_session.end_runoff_drag()
	if _runoff_moved:
		_runoff_moved = false
		runoff_edited.emit()
	return true


## Raises or lowers the grabbed area point to follow the mouse at `pixel`, redrawing the areas live.
func _drag_runoff(pixel: Vector2) -> bool:
	if _session.drag_runoff(_ray_origin(pixel), _ray_direction(pixel)):
		_runoff_moved = true
		_sync_areas()
	return true


## Terrain point editing's left button: a press starts a press that pans if dragged; a
## release that did not move is a click on the points.
func _on_left_terrain(pressed: bool, pixel: Vector2, origin: Vector3, direction: Vector3) -> bool:
	if pressed:
		controls.left(true, pixel)
		return true
	var was_click: bool = not controls.left_dragged()
	controls.left(false, pixel)
	if was_click:
		_click_terrain(origin, direction)
	return true


## A click while terrain points are edited: adds a point on the ground clicked while
## adding, else picks the pin on the ray or the point nearest the ground clicked.
## Returns true when it added or picked a point.
func _click_terrain(origin: Vector3, direction: Vector3) -> bool:
	if _session == null:
		return false
	var hit: Dictionary = preview.ground_hit(origin, direction)
	var at := Vector2(hit["at"].x, hit["at"].z)
	if terrain_adding:
		if hit["hit"]:
			terrain_tapped.emit(at)
		return hit["hit"]
	var id: String = land_markers.pin_at(origin, direction)
	if id == "" and hit["hit"]:
		id = _session.land_point_at(at, TERRAIN_PICK_M)
	if id != "":
		terrain_point_picked.emit(id)
	return id != ""
