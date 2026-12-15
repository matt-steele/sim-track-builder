## One editable setting, built from a field description the extension gives
## (TrackSession.fields / layout_fields): a label, then either a choice of
## options or a slider with a number box. Nothing about the field is hard-coded here.
extends VBoxContainer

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
	number.suffix = field["unit"]
	# Long units (km/h) would otherwise scroll the number out of a narrow box.
	number.get_line_edit().expand_to_text_length = true
	# Some values (lengths) may be typed past the slider's end.
	number.allow_greater = field["open_ended"]
	# The slider and box show the same value; either one edits it.
	slider.value_changed.connect(func(v: float) -> void: _on_number(v))
	number.value_changed.connect(func(v: float) -> void: _on_number(v))
	row.add_child(slider)
	row.add_child(number)
	add_child(row)
	if field["start_label"] != "":
		add_child(_end_labels(field["start_label"], field["end_label"]))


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


## Keeps the slider and box together, then reports the change.
func _on_number(value: float) -> void:
	slider.set_value_no_signal(value)
	number.set_value_no_signal(value)
	changed.emit(field_name, value)


## Shows `field`'s value and limits without reporting a change.
func update(field: Dictionary) -> void:
	if options != null:
		options.select(_values.find(field["value"]))
		return
	for range_control: Range in [slider, number]:
		range_control.min_value = field["min"]
		range_control.max_value = field["max"]
		range_control.step = field["step"]
		range_control.set_value_no_signal(field["value"])
