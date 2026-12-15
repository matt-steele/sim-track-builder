## A group of field rows built from field descriptions the extension gives (a list of
## field dictionaries, see ui/field_row.gd). Rows are rebuilt only when the set of
## fields changes, so a slider being dragged survives a refresh; otherwise each row
## just shows its new value. Changes are passed on with the field's name.
extends VBoxContainer

## The user changed field `field_name` to `value`.
signal changed(field_name: String, value: Variant)

const FieldRow := preload("res://ui/field_row.gd")

## The rows now shown, by field name.
var rows := {}
## What the rows were built for: the caller's key and the field names.
var _built_for := []


## Shows `fields`; `key` names what they belong to, so the same names on another
## owner (another element, say) still rebuild the rows.
func show_fields(fields: Array, key: Variant = null) -> void:
	var names := fields.map(func(f: Dictionary) -> String: return f["name"])
	var built_for := [key, names]
	if built_for != _built_for:
		_rebuild(fields)
		_built_for = built_for
		return
	for field: Dictionary in fields:
		rows[field["name"]].update(field)


## Removes every row now, rather than at the end of the frame, so none lingers.
func clear() -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()
	rows.clear()
	_built_for = []


## Replaces the rows with one per field in `fields`.
func _rebuild(fields: Array) -> void:
	clear()
	for field: Dictionary in fields:
		var row: VBoxContainer = FieldRow.new()
		row.configure(field)
		row.changed.connect(_on_row_changed)
		add_child(row)
		rows[field["name"]] = row


## Passes a row's change on.
func _on_row_changed(field_name: String, value: Variant) -> void:
	changed.emit(field_name, value)
