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


## Loads the editor into the window and returns `{shot name: Image}` for its fixed states.
## The editor is freed afterwards.
static func take(tree: SceneTree) -> Dictionary:
	tree.root.size = Config.UI_SIZE
	var main: Control = load(MAIN_SCENE).instantiate()
	tree.root.add_child(main)
	var pictures := {}
	await _settle(tree)
	pictures["ui_default"] = _grab(tree)
	main.file_bar.load_preset(PRESET_INDEX)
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
	await _settle(tree)
	pictures["ui_preview_3d"] = _grab(tree)
	tree.root.remove_child(main)
	main.free()
	return pictures
