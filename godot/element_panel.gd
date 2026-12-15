## The selected element's settings (TRK-1 to TRK-5): its type, then one control
## per field in the editor's fixed order. Controls are built from the field list
## the core reports, so limits and steps live in one place.
extends VBoxContainer

## Sent after any edit, so the editor can redraw the track.
signal edited

## Type names, in the core's kind order (0 straight, 1 corner, 2 chicane).
const KIND_NAMES := ["Straight", "Corner", "Chicane"]
## Labels and two-way choices for each field name.
const LABELS := {
	"direction": "Direction",
	"apex": "Apex",
	"turn_deg": "Degrees",
	"tightness": "Radius (fast to hairpin)",
	"radius_change": "Radius change (tightens to opens)",
	"width": "Width",
	"width_change": "Width change (narrows to widens)",
	"restriction": "Restriction (open to tight)",
	"length": "Length",
}
const CHOICES := {
	"apex": ["Single", "Double"],
}
## Direction words by kind: corners turn one way, chicanes kink one way first.
const DIRECTIONS := {1: ["Left", "Right"], 2: ["Left-right", "Right-left"]}

var editor: RefCounted
var index := -1
var _sliders := {}
var _readouts := {}
var _choices := {}
var _whole_track := CheckBox.new()
var _auto := Button.new()


func _ready() -> void:
	add_theme_constant_override("separation", 4)
	_whole_track.text = "Width applies to whole track"
	_auto.pressed.connect(_on_auto)


## Shows element `i` of `track_editor` (or a hint for -1), rebuilding the controls.
func show_element(track_editor: RefCounted, i: int) -> void:
	editor = track_editor
	index = i
	for child in get_children():
		if child != _whole_track and child != _auto:
			child.queue_free()
		else:
			remove_child(child)
	_sliders.clear()
	_readouts.clear()
	_choices.clear()
	var info: Dictionary = editor.element(i) if i >= 0 else {}
	if info.is_empty():
		_add_label("Click a piece of track to edit it, or add one below.")
		return
	_add_title(info["kind"])
	for field in info["fields"]:
		_add_field(field, info["kind"])
		if field["name"] == "width":
			add_child(_whole_track)
		if field["name"] == "length":
			add_child(_auto)
	_refresh_readouts(info)


## Updates values and readouts in place after an edit, so a slider being dragged stays put.
func sync() -> void:
	var info: Dictionary = editor.element(index) if index >= 0 else {}
	if info.is_empty():
		return
	for field in info["fields"]:
		var name: String = field["name"]
		if _sliders.has(name):
			var slider: HSlider = _sliders[name]
			slider.min_value = field["min"]
			slider.max_value = field["max"]
			slider.set_value_no_signal(field["value"])
		elif _choices.has(name):
			_choices[name].select(int(field["value"]))
	_refresh_readouts(info)


func _add_label(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(label)
	return label


func _add_title(kind: int) -> void:
	_add_label("Element %d" % (index + 1))
	var picker := OptionButton.new()
	for name in KIND_NAMES:
		picker.add_item(name)
	picker.select(kind)
	picker.item_selected.connect(_on_kind)
	add_child(picker)


func _add_field(field: Dictionary, kind: int) -> void:
	var name: String = field["name"]
	var options: Array = DIRECTIONS.get(kind, []) if name == "direction" else CHOICES.get(name, [])
	if not options.is_empty():
		_add_label(LABELS[name])
		var choice := OptionButton.new()
		for option in options:
			choice.add_item(option)
		choice.select(int(field["value"]))
		choice.item_selected.connect(func(i: int) -> void: _set(name, i))
		add_child(choice)
		_choices[name] = choice
		return
	_readouts[name] = _add_label(LABELS[name])
	var slider := HSlider.new()
	slider.min_value = field["min"]
	slider.max_value = field["max"]
	slider.step = field["step"]
	slider.value = field["value"]
	slider.value_changed.connect(func(v: float) -> void: _set(name, v))
	add_child(slider)
	_sliders[name] = slider


## Writes "Label: value" readouts; the radius slider shows the radius it gives.
func _refresh_readouts(info: Dictionary) -> void:
	for field in info["fields"]:
		var name: String = field["name"]
		if not _readouts.has(name):
			continue
		var value: float = field["value"]
		var shown := "%.2f" % value
		match name:
			"turn_deg":
				shown = "%.0f°" % value
			"width", "length":
				shown = "%.1f m" % value
			"tightness":
				shown = "%.0f m radius" % info["radius_m"]
		if name == "length" and info["auto_length"]:
			shown += " (auto)"
		_readouts[name].text = "%s: %s" % [LABELS[name], shown]
	_auto.text = "Automatic length"
	_auto.disabled = info["auto_length"]


func _set(name: String, value: float) -> void:
	var error: String
	if name == "width" and _whole_track.button_pressed:
		error = editor.set_all_widths(value)
	else:
		error = editor.set_field(index, name, value)
	if error != "":
		push_warning(error)
	sync()
	edited.emit()


func _on_kind(kind: int) -> void:
	editor.change_kind(index, kind)
	show_element(editor, index)
	edited.emit()


func _on_auto() -> void:
	editor.reset_length(index)
	sync()
	edited.emit()
