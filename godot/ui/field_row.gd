## One editable setting, built from a field description the extension gives
## (TrackSession.fields / layout_fields): a label, then either a choice of
## options or a slider with a number box. Nothing about the field is hard-coded here.
## Lengths and speeds show in the user's units (ui/units.gd) and are reported in
## the field's own metric unit.
extends VBoxContainer

const Units := preload("res://ui/units.gd")

## The user changed the value: `value` is the option's save value or the number.
signal changed(field_name: String, value: Variant)

## Field type names used in the descriptions.
const TYPE_CHOICE := "choice"
const TYPE_SLIDER := "slider"

## The field's save name.
var field_name := ""
var label := Label.new()
## Present for choice fields.
var options: OptionButton
## Present for slider fields.
var slider: HSlider
var number: SpinBox
## Save values of the options, by item index.
var _values: Array = []
## The field's metric unit (from the description), such as "m".
var _unit := ""
## The words under the slider's ends (`start_label`, `end_label` of the description).
var _end_words := ["", ""]
## The labels showing them, or empty when the field has none.
var _end_nodes: Array[Label] = []


## Builds the controls for `field` and shows its value.
func configure(field: Dictionary) -> void:
	field_name = field["name"]
	label.text = field["label"]
	add_child(label)
	if field["type"] == TYPE_CHOICE:
		_build_choice(field)
	else:
		_build_slider(field)
	update(field)


func _build_choice(field: Dictionary) -> void:
	options = OptionButton.new()
	for option: Dictionary in field["options"]:
		options.add_item(option["label"])
		_values.append(option["value"])
	options.item_selected.connect(func(i: int) -> void: changed.emit(field_name, _values[i]))
	add_child(options)


func _build_slider(field: Dictionary) -> void:
	var row := HBoxContainer.new()
	slider = HSlider.new()
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	number = SpinBox.new()
	_unit = field["unit"]
	number.suffix = Units.label(_unit, Units.current)
	# Long units (km/h) would otherwise scroll the number out of a narrow box.
	number.get_line_edit().expand_to_text_length = true
	# Some values (lengths) may be typed past the slider's end.
	number.allow_greater = field["open_ended"]
	# A slider over a huge range moves by ratio, so short values stay reachable.
	slider.exp_edit = field.get("log_scale", false)
	# The slider and box show the same value; either one edits it.
	slider.value_changed.connect(func(v: float) -> void: _on_number(v))
	number.value_changed.connect(func(v: float) -> void: _on_number(v))
	row.add_child(slider)
	row.add_child(number)
	add_child(row)
	if field["start_label"] != "":
		_end_words = [field["start_label"], field["end_label"]]
		var ends := _end_labels(field["start_label"], field["end_label"])
		_end_nodes.assign([ends.get_child(0), ends.get_child(1)])
		add_child(ends)


## A row with words under each end of the slider, such as "Fast" and "Hairpin".
func _end_labels(start: String, end: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	var low := Label.new()
	low.text = start
	low.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var high := Label.new()
	high.text = end
	row.add_child(low)
	row.add_child(high)
	return row


## The end labels' text: the words alone for a unitless slider, or the words with the
## value at each end ("Hairpin · 5 m") for one with a unit, whose range can change.
func _end_text(words: String, value_m: float) -> String:
	if _unit == "" or words == "":
		return words
	return "%s · %s" % [words, Units.text(value_m, _unit, Units.current, 0)]


## Keeps the slider and box together, then reports the change in the metric unit.
func _on_number(value: float) -> void:
	slider.set_value_no_signal(value)
	number.set_value_no_signal(value)
	changed.emit(field_name, Units.from_display(value, _unit, Units.current))


## Shows `field`'s value and limits without reporting a change.
func update(field: Dictionary) -> void:
	if options != null:
		options.select(_values.find(field["value"]))
		return
	# Shown in the current units; the description is always metric.
	var system := Units.current
	number.suffix = Units.label(_unit, system)
	if _end_nodes.size() == 2:
		_end_nodes[0].text = _end_text(_end_words[0], field["min"])
		_end_nodes[1].text = _end_text(_end_words[1], field["max"])
	for range_control: Range in [slider, number]:
		# A new range can clamp the value, which would report a change nobody made.
		range_control.set_block_signals(true)
		range_control.min_value = Units.to_display(field["min"], _unit, system)
		range_control.max_value = Units.to_display(field["max"], _unit, system)
		range_control.step = Units.nice_step(field["step"], _unit, system)
		range_control.set_value_no_signal(Units.to_display(field["value"], _unit, system))
		range_control.set_block_signals(false)
