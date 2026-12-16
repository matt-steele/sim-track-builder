## The ground material part of the Land terrain card (T-216): pick what the land and the
## grass areas look like (green lawn, dry dirt or scrub) from the bundled CC0 textures.
## The choices come from the core (NFR-18). The Land terrain card shows this section and
## passes its edits on; the 3D preview and the export follow the track's choice.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")

## Words shown in the section.
const HEADING_TEXT := "Ground material"
const HINT_TEXT := "What the land and the grass areas look like in the 3D preview and the export. Dry dirt and scrub suit a desert or scrubland track."

var picker := OptionButton.new()
var hint := Label.new()
## The track being edited.
var session: TrackSession
## The core's choices, as `{id, label}` in picker order.
var options: Array = []


## Builds the controls for `track_session`; `heading` makes the section's title.
func build(track_session: TrackSession, heading: Callable) -> void:
	session = track_session
	options = TrackSession.ground_material_options()
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(heading.call(HEADING_TEXT))
	for option in options:
		picker.add_item(option["label"])
	picker.item_selected.connect(func(index: int) -> void: apply(index))
	add_child(picker)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Sets the track's ground material to picker entry `index`; returns true when accepted.
func apply(index: int) -> bool:
	var error: String = session.set_ground_material(options[index]["id"])
	if error != "":
		refresh()
	edit_done.emit(error)
	return error == ""


## Shows the track's ground material in the picker.
func refresh() -> void:
	var id: String = session.ground_material()
	for index in options.size():
		if options[index]["id"] == id:
			picker.select(index)
