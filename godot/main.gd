## The editor window: oval settings on the left, a live preview on the right,
## and an Export button that writes an Assetto Corsa track folder.
extends Control

## Panel width, pixels.
const PANEL_WIDTH := 320.0
## Spacing between rows, pixels.
const GAP := 8
## Track id offered for export.
const DEFAULT_ID := "my_track"
## Slider step for the oval settings, metres.
const STEP_M := 1.0

var session := TrackSession.new()
## Loaded by path so the app runs without the editor's class cache (fresh checkouts, CI).
const TrackViewScript := preload("res://track_view.gd")

var view: Control = TrackViewScript.new()
## One spin box per oval setting, in the order TrackSession.set_oval takes them.
var boxes: Array[SpinBox] = []
var turn := OptionButton.new()
var track_id := LineEdit.new()
var out_dir := LineEdit.new()
var status := Label.new()
var lap := Label.new()
var dialog := FileDialog.new()


## Builds the window and shows the starting oval.
func _ready() -> void:
	_build_ui()
	_refresh()


## Adds a labelled spin box for one setting from TrackSession.settings() and returns it.
func _add_number(parent: Control, setting: Dictionary) -> SpinBox:
	var label := Label.new()
	label.text = setting["label"]
	parent.add_child(label)
	var box := SpinBox.new()
	box.min_value = setting["min"]
	box.max_value = setting["max"]
	box.step = STEP_M
	box.value = setting["value"]
	box.suffix = "m"
	box.value_changed.connect(func(_v: float) -> void: _refresh())
	parent.add_child(box)
	return box


## Lays out the settings panel on the left and the preview on the right.
func _build_ui() -> void:
	var split := HBoxContainer.new()
	split.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(split)
	var panel := VBoxContainer.new()
	panel.custom_minimum_size.x = PANEL_WIDTH
	panel.add_theme_constant_override("separation", GAP)
	split.add_child(panel)
	var title := Label.new()
	title.text = "Sim Track Builder (core %s)" % TrackSession.core_version()
	panel.add_child(title)
	# The settings, their ranges and the starting oval all come from the core.
	for setting in session.settings():
		boxes.append(_add_number(panel, setting))
	turn.add_item("Turns left")
	turn.add_item("Turns right")
	turn.select(0 if session.turns_left() else 1)
	turn.item_selected.connect(func(_i: int) -> void: _refresh())
	panel.add_child(turn)
	panel.add_child(lap)
	_add_export_controls(panel)
	view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_child(view)


## The id, folder chooser, Export button and status line.
func _add_export_controls(panel: Control) -> void:
	var id_label := Label.new()
	id_label.text = "Track id (folder name)"
	panel.add_child(id_label)
	track_id.text = DEFAULT_ID
	panel.add_child(track_id)
	var folder_label := Label.new()
	folder_label.text = "Export into folder"
	panel.add_child(folder_label)
	out_dir.text = _default_folder()
	panel.add_child(out_dir)
	var browse := Button.new()
	browse.text = "Choose folder..."
	browse.pressed.connect(func() -> void: dialog.popup_centered_ratio(0.6))
	panel.add_child(browse)
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.dir_selected.connect(func(path: String) -> void: out_dir.text = path)
	add_child(dialog)
	var export_button := Button.new()
	export_button.text = "Export track"
	export_button.pressed.connect(export_track)
	panel.add_child(export_button)
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	panel.add_child(status)


## Documents if the system has one, else the app's own data folder.
func _default_folder() -> String:
	var docs := OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS)
	return docs if docs != "" else OS.get_user_data_dir()


## Pushes the settings to the extension and redraws the preview.
func _refresh() -> void:
	var error := session.set_oval(boxes[0].value, boxes[1].value, boxes[2].value, turn.selected == 0)
	if error != "":
		status.text = "%s\n(The preview and export still use the last valid settings.)" % error
		return
	status.text = ""
	lap.text = "Lap length: %.0f m" % session.lap_length()
	view.set_outline(
		session.outline(TrackSession.EDGE_LEFT),
		session.outline(TrackSession.EDGE_RIGHT),
		session.outline(TrackSession.EDGE_CENTRE)
	)


## Writes the track folder and reports where, or why not. Returns true on success.
func export_track() -> bool:
	var result := session.export_track(out_dir.text, track_id.text)
	if result["ok"]:
		status.text = "Exported to %s\nCopy that folder into assettocorsa/content/tracks." % result["message"]
	else:
		status.text = "Export failed: %s" % result["message"]
	return result["ok"]
