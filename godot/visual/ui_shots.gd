## Screenshots of the editor screen in fixed states, for the visual check's smoke pictures.
extends RefCounted

const Config := preload("res://visual/visual_config.gd")

## Scene of the editor, and the preset shown in the second picture (index into the preset list).
const MAIN_SCENE := "res://main.tscn"
const PRESET_INDEX := 0
## Element selected in the second picture.
const SELECTED_ELEMENT := 1
## Elevation points added for the third picture (the Elevation view, T-052): plan
## distance and height, metres, then the point split and banked by raising its left edge.
const ELEVATION_POINTS := [Vector2(40.0, 4.0), Vector2(110.0, -2.0), Vector2(190.0, 6.0)]
const BANKED_LEFT_M := 7.5
## The fourth picture (kerbs, T-020): how far to zoom in on the first kerb so its
## stripes show, and which kerb is selected.
const KERB_ZOOM := 6.0
const KERB_SELECTED := 1
## The sixth picture (kerbs in the 3D preview, T-020): which kerb mesh the camera
## frames, and how steeply it looks down on it, degrees.
const PREVIEW_KERB_MESH := 0
const PREVIEW_KERB_PITCH_DEG := 25.0
## The seventh picture (walls in the 3D preview, T-022): the preset's wall is one of each
## kind along the first straight, between these road-edge sample indexes, and the camera
## looks down on the first wall mesh at this angle, degrees.
const WALL_KINDS := ["concrete", "tyreWall", "armco", "catchFence"]
const WALL_FIRST_SAMPLE := 2
const WALL_LAST_SAMPLE := 10
const PREVIEW_WALL_PITCH_DEG := 30.0


## Frames the editor needs after a change before it has laid out and drawn.
static func _settle(tree: SceneTree) -> void:
	for i in Config.SETTLE_FRAMES:
		await tree.process_frame


## Grabs the window as an image.
static func _grab(tree: SceneTree) -> Image:
	return tree.root.get_texture().get_image()


## Raises the track at ELEVATION_POINTS and banks the last one.
static func _add_hills(session: TrackSession) -> void:
	var id := ""
	for p: Vector2 in ELEVATION_POINTS:
		id = session.add_elevation_at_s(p.x)
		session.set_elevation_height(id, "both", p.y)
	session.set_elevation_linked(id, false)
	session.set_elevation_height(id, "left", BANKED_LEFT_M)


## Places the default kerbs on the preset, turns kerb editing on with one selected, and
## zooms the map in on that kerb.
static func _show_kerbs(tree: SceneTree, main: Control) -> void:
	main.map_area.show_view(main.map_area.View.MAP)
	main.kerb_panel.place_defaults()
	main.kerb_panel.set_editing(true)
	var kerb: Dictionary = main.session.kerbs()[KERB_SELECTED]
	main.pick(-1)
	main.pick_kerb(kerb["id"])
	main.view.fit()
	await _settle(tree)
	var outer: PackedVector2Array = kerb["outer"]
	var at: Vector2 = main.view.camera.to_view(outer[outer.size() / 2])
	main.view.camera.pan(main.view.size / 2.0 - at)
	main.view.camera.zoom_at(main.view.size / 2.0, KERB_ZOOM)
	main.view.queue_redraw()
	await _settle(tree)


## Shows the 3D preview with the camera framing one kerb from a low angle.
static func _show_preview_kerbs(tree: SceneTree, main: Control) -> void:
	var preview: SubViewportContainer = main.map_area.preview
	main.map_area.show_view(main.map_area.View.PREVIEW)
	# The ground may still be fitting on the worker (T-183); shots need it settled.
	preview.finish_ground()
	await _settle(tree)
	preview.orbit.frame(preview.kerbs[PREVIEW_KERB_MESH].get_aabb())
	preview.orbit.pitch = deg_to_rad(PREVIEW_KERB_PITCH_DEG)
	preview._apply_camera()
	await _settle(tree)


## Puts one wall of each kind on the road, one after another on the left edge, and
## shows the 3D preview with the camera framing them from a low angle.
static func _show_preview_walls(tree: SceneTree, main: Control) -> void:
	var edge: PackedVector2Array = main.session.edge(0)
	var span := WALL_LAST_SAMPLE - WALL_FIRST_SAMPLE
	for i in WALL_KINDS.size():
		var from := WALL_FIRST_SAMPLE + i * span
		main.session.add_wall_between(WALL_KINDS[i], edge[from], edge[from + span - 1], true)
	var preview: SubViewportContainer = main.map_area.preview
	main.on_edited()
	main.map_area.show_view(main.map_area.View.PREVIEW)
	preview.finish_ground()
	await _settle(tree)
	var frame := AABB()
	for wall: MeshInstance3D in preview.walls:
		frame = wall.get_aabb() if frame.size == Vector3.ZERO else frame.merge(wall.get_aabb())
	preview.orbit.frame(frame)
	preview.orbit.pitch = deg_to_rad(PREVIEW_WALL_PITCH_DEG)
	preview._apply_camera()
	await _settle(tree)


## Loads the editor into the window and returns `{shot name: Image}` for its fixed states.
## The editor is freed afterwards.
static func take(tree: SceneTree) -> Dictionary:
	tree.root.size = Config.UI_SIZE
	var main: Control = load(MAIN_SCENE).instantiate()
	tree.root.add_child(main)
	var pictures := {}
	await _settle(tree)
	pictures["ui_default"] = _grab(tree)
	main.file_actions.load_preset(PRESET_INDEX)
	main.pick(SELECTED_ELEMENT)
	main.view.fit()
	await _settle(tree)
	pictures["ui_preset_selected"] = _grab(tree)
	_add_hills(main.session)
	main.map_area.show_view(main.map_area.View.ELEVATION)
	main.on_edited()
	await _settle(tree)
	pictures["ui_elevation_view"] = _grab(tree)
	# The same hills in the 3D preview, drawn with the track shaders and sky (T-057).
	main.map_area.show_view(main.map_area.View.PREVIEW)
	# The road's wear is painted on a worker (T-175); the shot needs it settled.
	main.map_area.preview.finish_ground()
	await _settle(tree)
	pictures["ui_preview_3d"] = _grab(tree)
	# Back on the map, the default kerbs, one selected (T-020), then them in 3D.
	await _show_kerbs(tree, main)
	pictures["ui_kerbs"] = _grab(tree)
	await _show_preview_kerbs(tree, main)
	pictures["ui_preview_kerbs"] = _grab(tree)
	await _show_preview_walls(tree, main)
	pictures["ui_preview_walls"] = _grab(tree)
	tree.root.remove_child(main)
	main.free()
	return pictures
