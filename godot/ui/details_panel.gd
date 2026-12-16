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
	boundary_check = CheckBox.new()
	boundary_check.text = BOUNDARY_TEXT
	boundary_check.button_pressed = session.boundary_wall()
	boundary_check.toggled.connect(_on_boundary_toggled)
	add_child(boundary_check)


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
