## A numeric table of editable rows (T-128, U-11): one selectable button per row and
## one length box per column. Used for the elevation points and the profile slices,
## so a hill or a camber can be typed in. Rows are rebuilt only when the set of rows
## changes, so a box being typed in keeps its focus while its row is edited.
extends VBoxContainer

const UnitSpin := preload("res://ui/unit_spin.gd")

## A box was edited: the row's id, the column index and the new value in metres.
signal cell_edited(id: String, column: int, value_m: float)
## A row's button was pressed.
signal row_selected(id: String)

## Spacing between rows, pixels.
const GAP := 2
## Step of every box, metres.
const STEP_M := 0.1

## One column's header, range and step, metres. Set before `show_rows`.
var column_titles: PackedStringArray = []
var column_low := 0.0
var column_high := 1.0
var _header := HBoxContainer.new()
## The row ids now built, in order.
var _built_ids: Array = []
## Row widgets by id: {button, spins}.
var _rows := {}


func _init() -> void:
	add_theme_constant_override("separation", GAP)


## Shows `rows` (each {id, label, values: Array of metres, selected: bool}).
func show_rows(rows: Array) -> void:
	var ids := rows.map(func(r: Dictionary) -> String: return r["id"])
	if ids != _built_ids:
		_rebuild(rows)
		_built_ids = ids
	for row: Dictionary in rows:
		_update(row)


## Sets the column ranges (metres), one low/high pair for all boxes.
func set_range(low: float, high: float) -> void:
	column_low = low
	column_high = high


## Rebuilds the header and one line per row.
func _rebuild(rows: Array) -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()
	_rows.clear()
	_header = HBoxContainer.new()
	for title in column_titles:
		var label := Label.new()
		label.text = title
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_header.add_child(label)
	add_child(_header)
	for row: Dictionary in rows:
		add_child(_build_row(row))


## One row's line: its button, then a box per column.
func _build_row(row: Dictionary) -> HBoxContainer:
	var line := HBoxContainer.new()
	var button := Button.new()
	button.toggle_mode = true
	var id: String = row["id"]
	button.pressed.connect(func() -> void: row_selected.emit(id))
	line.add_child(button)
	var spins: Array = []
	for column in column_titles.size():
		var spin: SpinBox = UnitSpin.new()
		spin.set_metric_range(column_low, column_high, STEP_M)
		var index := column
		spin.metric_changed.connect(func(value: float) -> void: cell_edited.emit(id, index, value))
		line.add_child(spin)
		spins.append(spin)
	_rows[id] = {"button": button, "spins": spins}
	return line


## Shows one row's label, selection and values, without reporting edits.
func _update(row: Dictionary) -> void:
	var widgets: Dictionary = _rows[row["id"]]
	var button: Button = widgets["button"]
	button.text = row["label"]
	button.set_pressed_no_signal(row["selected"])
	var values: Array = row["values"]
	for column in values.size():
		var spin: SpinBox = widgets["spins"][column]
		# A box being typed in is left alone.
		if not spin.get_line_edit().has_focus():
			spin.set_metric_range(column_low, column_high, STEP_M)
			spin.show_metric(values[column])


## The selection button of row `id`, or null when there is no such row.
func row_button(id: String) -> Button:
	return _rows[id]["button"] if _rows.has(id) else null


## The boxes of row `id` (one per column), or empty when there is no such row.
func row_spins(id: String) -> Array:
	return _rows[id]["spins"] if _rows.has(id) else []
