## The "Performance" group of Export settings: which preset (Low, Medium or High) the
## Blender stage builds the track for. The preset names come from the extension
## (`TrackSession.performance_presets`), the choice is saved with the track, and one
## pick is one undo step.
extends "res://ui/panel.gd"

## Section heading.
const HEADING_TEXT := "Performance"
## What the choice does, shown under the picker.
const NOTE_TEXT := "Low, Medium and High set how much scenery the polished export keeps and how far it is drawn."

## The picker; item metadata holds each preset's name.
var picker := OptionButton.new()


func _build() -> void:
	add_child(heading(HEADING_TEXT))
	for preset: String in session.performance_presets():
		picker.add_item(preset.capitalize())
		picker.set_item_metadata(picker.item_count - 1, preset)
	picker.item_selected.connect(_on_picked)
	add_child(picker)
	var note := Label.new()
	note.text = NOTE_TEXT
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(note)
	_show_current()


## The preset name at picker `index`.
func preset_at(index: int) -> String:
	return picker.get_item_metadata(index)


## Selects the item for the session's preset, without sending anything.
func _show_current() -> void:
	var current := session.performance_preset()
	for index in picker.item_count:
		if preset_at(index) == current:
			picker.select(index)


## Shows what the session holds, for example after an undo.
func refresh() -> void:
	_show_current()


## Sends the picked preset to the session and passes on the edit or the refusal.
func _on_picked(index: int) -> void:
	if report(session.set_performance_preset(preset_at(index))):
		return
	_show_current()
