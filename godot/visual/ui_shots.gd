## Screenshots of the editor screen in fixed states, for the visual check's smoke pictures.
extends RefCounted

const Config := preload("res://visual/visual_config.gd")

## Scene of the editor, and the preset shown in the second picture (index into the preset list).
const MAIN_SCENE := "res://main.tscn"
const PRESET_INDEX := 0
## Element selected in the second picture.
const SELECTED_ELEMENT := 1


## Frames the editor needs after a change before it has laid out and drawn.
static func _settle(tree: SceneTree) -> void:
	for i in Config.SETTLE_FRAMES:
		await tree.process_frame


## Grabs the window as an image.
static func _grab(tree: SceneTree) -> Image:
	return tree.root.get_texture().get_image()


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
	tree.root.remove_child(main)
	main.free()
	return pictures
