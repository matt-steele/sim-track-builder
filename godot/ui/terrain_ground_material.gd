## The ground material part of the Land terrain card (T-216): pick what the land and the
## grass areas look like (green lawn, dry dirt, scrub or tarmac from the bundled CC0 textures, or
## the track's own background photo, T-218).
## A colour picker beside it moves the ground to any average colour (a green lawn, red
## desert, grey tarmac); "Use the material's colour" puts the material's own back.
## The choices come from the core (NFR-18). The Land terrain card shows this section and
## passes its edits on; the 3D preview and the export follow the track's choice.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")

## Words shown in the section.
const HEADING_TEXT := "Ground material"
const HINT_TEXT := "What the land and the grass areas look like in the 3D preview and the export. Dry dirt and scrub suit a desert or scrubland track. Tarmac suits a parking lot or paved site, and the land then grips like the road. Site photo lays your background photo on the ground where it lies on the map."
## Narrowest the colour button is drawn, pixels.
const COLOUR_BUTTON_MIN_WIDTH := 48.0
const COLOUR_LABEL_TEXT := "Ground colour"
const COLOUR_RESET_TEXT := "Use the material's colour"
const COLOUR_HINT_TEXT := "Moves the ground's average colour; its texture detail stays. The site photo keeps its own colours."
## Shown on the Site photo choice while there is no background photo to use.
const NEEDS_PHOTO_TEXT := "Add a background photo first."

var picker := OptionButton.new()
var hint := Label.new()
## The colour picker (applied when its popup closes, so a drag is one rebuild).
var colour_button := ColorPickerButton.new()
## Puts the material's own colour back.
var colour_reset := Button.new()
var colour_hint := Label.new()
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
	_build_colour()


## The ground colour controls: a label, the picker and the reset button, and a hint.
func _build_colour() -> void:
	var label := Label.new()
	label.text = COLOUR_LABEL_TEXT
	add_child(label)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	colour_button.edit_alpha = false
	colour_button.custom_minimum_size = Vector2(COLOUR_BUTTON_MIN_WIDTH, 0.0)
	colour_button.popup_closed.connect(func() -> void: apply_closed_colour())
	row.add_child(colour_button)
	colour_reset.text = COLOUR_RESET_TEXT
	colour_reset.pressed.connect(func() -> void: reset_colour())
	row.add_child(colour_reset)
	add_child(row)
	colour_hint.text = COLOUR_HINT_TEXT
	colour_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	colour_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(colour_hint)


## Applies the colour the picker closed on, unless it is the one already shown (the picker
## was opened and closed unchanged), which would pin the material's own colour as a pick.
## Returns true when a colour was applied.
func apply_closed_colour() -> bool:
	if colour_button.color.to_html(false) == session.ground_colour():
		return false
	return apply_colour(colour_button.color)


## Picks `colour` as the track's ground colour; returns true when accepted.
func apply_colour(colour: Color) -> bool:
	var error: String = session.set_ground_colour(colour.to_html(false))
	if error != "":
		refresh()
	edit_done.emit(error)
	return error == ""


## Goes back to the material's own colour; returns true when accepted.
func reset_colour() -> bool:
	var error: String = session.set_ground_colour("")
	refresh()
	edit_done.emit(error)
	return error == ""


## Sets the track's ground material to picker entry `index`; returns true when accepted.
func apply(index: int) -> bool:
	var error: String = session.set_ground_material(options[index]["id"])
	if error != "":
		refresh()
	edit_done.emit(error)
	return error == ""


## Shows the track's ground material in the picker, and leaves the choices made from the
## background photo off while the track has none.
func refresh() -> void:
	var id: String = session.ground_material()
	var has_photo: bool = not session.photo_view().is_empty()
	for index in options.size():
		if options[index]["id"] == id:
			picker.select(index)
		var unavailable: bool = options[index]["needs_photo"] and not has_photo
		picker.set_item_disabled(index, unavailable)
		picker.set_item_tooltip(index, NEEDS_PHOTO_TEXT if unavailable else "")
	# The picker shows the picked colour or the material's own; the photo has no colour to pick.
	colour_button.color = Color.html(session.ground_colour())
	colour_button.disabled = id == "site_photo"
	colour_reset.disabled = id == "site_photo" or not session.ground_colour_is_picked()
