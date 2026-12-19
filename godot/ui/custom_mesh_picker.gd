## The Custom category's controls in the Decor card (T-275, T-276): load a model file
## (FBX), see what the import found (size in metres, triangles, anything to check), and
## choose which of the track's meshes the next click places. The loading and the checks
## are the core's; this only shows them.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## Words shown in the section.
const LOAD_TEXT := "Load model..."
const NONE_TEXT := "Load a model file, or pick one already in this track."
const LOADED_TEXT := "Loaded %s: %d triangles, %.1f × %.1f × %.1f m. Click the map to place it."
const WARNING_TEXT := "Check: %s"
const ASSET_TEXT := "%s · %d triangles"
const FILTER_TEXT := "%s ; %s models"
const HINT_TEXT := "Models are kept inside the track file, so it opens anywhere. They export as drawn-only meshes: cars drive through them. The size above is in metres after the file's own units and up axis are converted; if it looks wrong, resize the item."

var info_label := Label.new()
var load_button := Button.new()
## The meshes the track already holds, to place another copy of.
var asset_picker := OptionButton.new()
## The ids of the meshes the picker lists, in its order.
var asset_ids := PackedStringArray()
var dialog := FileDialog.new()
## The global look of the file dialog.
var place_dialog: RefCounted = GlobalDialog.new(dialog, "custom_mesh_file", null)
## The track being edited.
var session: TrackSession
## What the last loaded file said, kept to show again after a refresh.
var loaded_text := ""


## Builds the controls for `track_session`.
func build(track_session: TrackSession) -> void:
	session = track_session
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	load_button.text = LOAD_TEXT
	load_button.pressed.connect(show_dialog)
	add_child(load_button)
	info_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(info_label)
	add_child(asset_picker)
	var hint := Label.new()
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	var filters := PackedStringArray()
	for extension: String in TrackSession.custom_mesh_extensions():
		filters.append(FILTER_TEXT % ["*." + extension, extension.to_upper()])
	dialog.filters = filters
	dialog.file_selected.connect(load_file)
	add_child(dialog)
	refresh()


## Opens the file dialog.
func show_dialog() -> void:
	place_dialog.show()


## Loads the model at `path`; returns true when it was accepted.
func load_file(path: String) -> bool:
	var result: Dictionary = session.load_custom_mesh(path)
	if result["error"] != "":
		edit_done.emit(result["error"])
		return false
	var size: Vector3 = result["size"]
	loaded_text = LOADED_TEXT % [result["file_name"], result["triangles"], size.x, size.y, size.z]
	for warning: String in result["warnings"]:
		loaded_text += "\n" + WARNING_TEXT % warning
	refresh()
	edit_done.emit("")
	return true


## Whether a click on the map can place something: a loaded model, or one in the track.
func can_place() -> bool:
	return session.has_loaded_mesh() or not asset_ids.is_empty()


## Places the loaded model at map position `at`, or else a copy of the chosen mesh in
## the track. Returns `{id, error}` (one is empty).
func place(at: Vector2) -> Dictionary:
	var result: Dictionary
	if session.has_loaded_mesh():
		result = session.place_loaded_mesh(at)
	elif asset_ids.is_empty():
		result = {"id": "", "error": NONE_TEXT}
	else:
		result = session.add_custom_at(asset_ids[maxi(asset_picker.selected, 0)], at)
	if result["error"] == "":
		loaded_text = ""
	refresh()
	return result


## Shows what is loaded and lists the track's meshes.
func refresh() -> void:
	var chosen := asset_picker.selected
	asset_picker.clear()
	asset_ids = PackedStringArray()
	for asset: Dictionary in session.custom_assets():
		asset_picker.add_item(ASSET_TEXT % [asset["name"], asset["triangles"]])
		asset_ids.append(asset["id"])
	if asset_picker.item_count > 0:
		asset_picker.select(clampi(chosen, 0, asset_picker.item_count - 1))
	asset_picker.visible = asset_picker.item_count > 0
	info_label.text = loaded_text if session.has_loaded_mesh() else NONE_TEXT
