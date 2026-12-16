## The element card's corner name (T-041): a name for the selected corner, written to
## the export's `data/sections.ini` so AC and Formula Libre show it. It is sent when
## Enter is pressed or the box loses focus; an empty name clears it.
extends "res://ui/panel.gd"

## Words shown in the section.
const TITLE_TEXT := "Corner name"
const HINT_TEXT := "Shown in AC, e.g. Andretti Hairpin"

var name_edit := LineEdit.new()
## The name last sent or shown, so an unchanged box sends nothing.
var _sent := ""


func _build() -> void:
	add_child(heading(TITLE_TEXT))
	name_edit.placeholder_text = HINT_TEXT
	name_edit.max_length = TrackSession.max_corner_name_chars()
	name_edit.text_submitted.connect(func(_text: String) -> void: commit())
	name_edit.focus_exited.connect(commit)
	add_child(name_edit)


## Sends the box's text as the selected element's name when it changed. Returns true
## when the session took it, false when it was unchanged or refused.
func commit() -> bool:
	var text := name_edit.text
	if text == _sent:
		return false
	_sent = text
	return report(session.set_corner_name(session.selected(), text))


## Shows the selected element's name, offered only for a corner; a box being typed in
## keeps its text.
func refresh() -> void:
	var at: int = session.selected()
	visible = at >= 0 and session.kind_name(at) == "corner"
	if not visible or name_edit.has_focus():
		return
	_sent = session.corner_name(at)
	name_edit.text = _sent
