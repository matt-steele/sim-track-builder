## The "Track details" group of Export settings (B-09): the display name, country, city,
## description, tags, author and version that `ui_track.json` shows in AC's track list.
## The fields and their hints come from the extension (`TrackSession.track_details`), and
## each is saved with the track. A change is sent when the user presses Enter or leaves
## the field, so typing a word is one undo step and one refresh.
extends "res://ui/panel.gd"

## Section heading.
const HEADING_TEXT := "Track details"
## Lines tall a multi-line field is.
const MULTILINE_LINES := 3

## Label of the switch for the wall round the edge of the land (T-091).
const BOUNDARY_TEXT := "Wall round the edge of the map"

## Label of the biome picker (T-289).
const BIOME_TEXT := "Biome"
## Label of the picker's first item, which leaves the biome to the tags and land cover.
const AUTO_TEXT := "Auto"

## The biome picker; item metadata holds each biome's name, empty for Auto.
var biome_picker := OptionButton.new()
## The line under the biome picker: what Auto does, or the unlisted-biome notice.
var biome_note := Label.new()
## The boundary wall switch, below the text fields.
var boundary_check: CheckBox
## The text controls now shown, by detail name.
var inputs := {}
## The text each control last sent or was given, by name, so unchanged fields send nothing.
var _sent := {}


func _build() -> void:
	add_child(heading(HEADING_TEXT))
	for field: Dictionary in session.track_details():
		var label := Label.new()
		label.text = field["label"]
		add_child(label)
		var input := _make_input(field)
		inputs[field["name"]] = input
		add_child(input)
	_build_biome()
	boundary_check = CheckBox.new()
	boundary_check.text = BOUNDARY_TEXT
	boundary_check.button_pressed = session.boundary_wall()
	boundary_check.toggled.connect(_on_boundary_toggled)
	add_child(boundary_check)


## The biome picker and its note: Auto first, then the extension's biomes.
func _build_biome() -> void:
	var label := Label.new()
	label.text = BIOME_TEXT
	add_child(label)
	biome_picker.add_item(AUTO_TEXT)
	biome_picker.set_item_metadata(0, "")
	for biome: String in session.biomes():
		biome_picker.add_item(biome.capitalize())
		biome_picker.set_item_metadata(biome_picker.item_count - 1, biome)
	biome_picker.item_selected.connect(_on_biome_picked)
	add_child(biome_picker)
	biome_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(biome_note)
	_show_biome()


## The biome name at picker `index`; empty for Auto.
func biome_at(index: int) -> String:
	return biome_picker.get_item_metadata(index)


## Selects the item for the session's biome (none when the save names one the picker does
## not list) and shows the note, without sending anything.
func _show_biome() -> void:
	var current := session.biome()
	biome_picker.selected = -1
	for index in biome_picker.item_count:
		if biome_at(index) == current:
			biome_picker.select(index)
	biome_note.text = session.biome_note()


## Sends the picked biome to the session and passes on the edit or the refusal.
func _on_biome_picked(index: int) -> void:
	if not report(session.set_biome(biome_at(index))):
		_show_biome()


## The control for one field: a line, or a few lines for a long text.
func _make_input(field: Dictionary) -> Control:
	var name: String = field["name"]
	if field["multiline"]:
		var box := TextEdit.new()
		box.placeholder_text = field["hint"]
		box.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
		box.scroll_fit_content_height = false
		box.custom_minimum_size.y = MULTILINE_LINES * box.get_line_height()
		box.focus_exited.connect(func() -> void: commit(name))
		return box
	var line := LineEdit.new()
	line.placeholder_text = field["hint"]
	line.text_submitted.connect(func(_text: String) -> void: commit(name))
	line.focus_exited.connect(func() -> void: commit(name))
	return line


## The text in the control for detail `name`.
func text_of(name: String) -> String:
	return inputs[name].text


## Sends the control's text to the session when it changed since it was last sent or
## shown. Returns true when the session took it, false when it was unchanged or refused
## (a refusal is reported, and the control shows the session's value once it loses focus).
func commit(name: String) -> bool:
	var text := text_of(name)
	if text == _sent.get(name, ""):
		return false
	_sent[name] = text
	return report(session.set_track_detail(name, text))


## Shows what the session holds; a control being typed in keeps its text.
func refresh() -> void:
	boundary_check.set_pressed_no_signal(session.boundary_wall())
	_show_biome()
	for field: Dictionary in session.track_details():
		var name: String = field["name"]
		var input: Control = inputs.get(name)
		if input == null or input.has_focus():
			continue
		input.text = field["value"]
		_sent[name] = field["value"]


## Sends the boundary wall switch to the session and passes on the edit or the refusal.
func _on_boundary_toggled(on: bool) -> void:
	if report(session.set_boundary_wall(on)):
		return
	boundary_check.set_pressed_no_signal(session.boundary_wall())
