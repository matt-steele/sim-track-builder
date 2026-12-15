## The editor window: oval settings on the left, a live preview on the right,
## and an Export button that writes an Assetto Corsa track folder.
extends Control

## Panel width, pixels.
const PANEL_WIDTH := 320.0
## Spacing between rows, pixels.
const GAP := 8
## Defaults shown when the app starts, metres (the same oval the command line makes).
const DEFAULT_STRAIGHT := 500.0
const DEFAULT_RADIUS := 150.0
const DEFAULT_WIDTH := 14.0
const DEFAULT_ID := "my_track"
## Settings limits, metres.
const MIN_STRAIGHT := 100.0
const MAX_STRAIGHT := 3000.0
const MIN_RADIUS := 30.0
const MAX_RADIUS := 600.0
const MIN_WIDTH := 6.0
const MAX_WIDTH := 30.0
## Preview edge indexes understood by the extension.
const EDGE_CENTRE := 0
const EDGE_LEFT := 1
const EDGE_RIGHT := 2

var session := TrackSession.new()
## Loaded by path so the app runs without the editor's class cache (fresh checkouts, CI).
const TrackViewScript := preload("res://track_view.gd")

var view: Control = TrackViewScript.new()
var straight := SpinBox.new()
var radius := SpinBox.new()
var road_width := SpinBox.new()
var turn := OptionButton.new()
var track_id := LineEdit.new()
var out_dir := LineEdit.new()
var status := Label.new()
var lap := Label.new()
var dialog := FileDialog.new()


func _ready() -> void:
	_build_ui()
	_refresh()


## Creates a labelled spin box row and returns the box.
func _add_number(parent: Control, text: String, box: SpinBox, lo: float, hi: float, value: float) -> void:
	var label := Label.new()
	label.text = text
	parent.add_child(label)
	box.min_value = lo
	box.max_value = hi
	box.step = 1.0
	box.value = value
	box.suffix = "m"
	box.value_changed.connect(func(_v: float) -> void: _refresh())
	parent.add_child(box)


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
	_add_number(panel, "Straight length", straight, MIN_STRAIGHT, MAX_STRAIGHT, DEFAULT_STRAIGHT)
	_add_number(panel, "Turn radius", radius, MIN_RADIUS, MAX_RADIUS, DEFAULT_RADIUS)
	_add_number(panel, "Road width", road_width, MIN_WIDTH, MAX_WIDTH, DEFAULT_WIDTH)
	turn.add_item("Turns left")
	turn.add_item("Turns right")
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
	var error := session.set_oval(straight.value, radius.value, road_width.value, turn.selected == 0)
	if error != "":
		status.text = "%s\n(The preview and export still use the last valid settings.)" % error
		return
	status.text = ""
	lap.text = "Lap length: %.0f m" % session.lap_length()
	view.set_outline(session.outline(EDGE_LEFT), session.outline(EDGE_RIGHT), session.outline(EDGE_CENTRE))


## Writes the track folder and reports where, or why not. Returns true on success.
func export_track() -> bool:
	var result := session.export_track(out_dir.text, track_id.text)
	if result["ok"]:
		status.text = "Exported to %s\nCopy that folder into assettocorsa/content/tracks." % result["message"]
	else:
		status.text = "Export failed: %s" % result["message"]
	return result["ok"]
