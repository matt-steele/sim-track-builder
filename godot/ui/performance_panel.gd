## The "Performance" group of Export settings: which preset (Low, Medium or High) the
## Blender stage builds the track for. The preset names come from the extension
## (`TrackSession.performance_presets`), the choice is saved with the track, and one
## pick is one undo step.
extends "res://ui/panel.gd"

## Heading of the custom overrides, shown under the picker.
const OVERRIDES_HEADING := "Custom overrides (empty keeps the preset)"
## Width of an override's text box, pixels.
const EDIT_WIDTH := 110
## Section heading.
const HEADING_TEXT := "Performance"
## What the choice does, shown under the picker.
const NOTE_TEXT := "Low, Medium and High set how much scenery the polished export keeps and how far it is drawn."

## What the track may use after the cars' reserve; the extension writes the sentence.
var budget_label := Label.new()
## The picker; item metadata holds each preset's name.
var picker := OptionButton.new()
## One text box per override, keyed by its save name.
var override_edits := {}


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
	_build_overrides()
	budget_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(budget_label)
	_show_current()


## Adds a labelled text box for each custom override the session lists.
func _build_overrides() -> void:
	var caption := Label.new()
	caption.text = OVERRIDES_HEADING
	add_child(caption)
	for row: Dictionary in session.performance_overrides():
		var line := HBoxContainer.new()
		var label := Label.new()
		label.text = row["label"]
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		line.add_child(label)
		var edit := LineEdit.new()
		edit.placeholder_text = row["hint"]
		edit.tooltip_text = "%d to %d" % [row["min"], row["max"]]
		edit.custom_minimum_size.x = EDIT_WIDTH
		var key: String = row["name"]
		edit.text_submitted.connect(func(text: String) -> void: _on_override(key, text))
		edit.focus_exited.connect(func() -> void: _on_override(key, edit.text))
		line.add_child(edit)
		override_edits[key] = edit
		add_child(line)


## The preset name at picker `index`.
func preset_at(index: int) -> String:
	return picker.get_item_metadata(index)


## Selects the item for the session's preset and fills the override boxes from the
## session, without sending anything.
func _show_current() -> void:
	_show_budget()
	for row: Dictionary in session.performance_overrides():
		var edit: LineEdit = override_edits.get(row["name"])
		if edit != null:
			edit.text = row["value"]
	var current := session.performance_preset()
	for index in picker.item_count:
		if preset_at(index) == current:
			picker.select(index)


## Shows what the track may use after the cars' reserve, for the preset and caps now held.
func _show_budget() -> void:
	budget_label.text = session.performance_budget_summary()


## Shows what the session holds, for example after an undo.
func refresh() -> void:
	_show_current()


## Sends the picked preset to the session and passes on the edit or the refusal.
func _on_picked(index: int) -> void:
	if report(session.set_performance_preset(preset_at(index))):
		_show_budget()
		return
	_show_current()


## Sends one override to the session when its text changed; a refusal puts the
## session's value back. Empty text clears the override.
func _on_override(key: String, text: String) -> void:
	var held := ""
	for row: Dictionary in session.performance_overrides():
		if row["name"] == key:
			held = row["value"]
	if text.strip_edges() == held:
		return
	if report(session.set_track_detail(key, text)):
		_show_budget()
		return
	_show_current()
