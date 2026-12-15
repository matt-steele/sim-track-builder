## Whole-track settings: one width for every element (TRK-2), the rotation
## (TRK-18), closing the layout into a circuit (TRK-12), reversing the driving
## direction, and the lap length.
extends "res://ui/panel.gd"

const FieldRow := preload("res://ui/field_row.gd")

var length_label := Label.new()
var loop_button := Button.new()
var reverse_button := Button.new()
## The field rows, by field name.
var rows := {}


func _build() -> void:
	add_child(heading("Track"))
	add_child(length_label)
	loop_button.pressed.connect(toggle_loop)
	add_child(loop_button)
	reverse_button.text = "Reverse direction"
	reverse_button.tooltip_text = "Drive the same road the other way: the arrows on the map show the direction."
	reverse_button.pressed.connect(reverse_direction)
	add_child(reverse_button)
	for field: Dictionary in session.layout_fields():
		var row: VBoxContainer = FieldRow.new()
		row.configure(field)
		row.changed.connect(set_layout_field)
		add_child(row)
		rows[field["name"]] = row


## Sets a whole-track setting.
func set_layout_field(field_name: String, value: Variant) -> bool:
	return report(session.set_layout_field(field_name, value))


## Closes the layout, or opens it again.
func toggle_loop() -> bool:
	var state: Dictionary = session.loop_state()
	return report(session.set_closed(not state["wanted"]))


## Reverses the driving direction; the road stays where it is.
func reverse_direction() -> bool:
	return report(session.reverse_direction())


## The loop button's words for a loop state.
static func loop_text(state: Dictionary) -> String:
	if not state["wanted"]:
		return "Close loop" if state["can_close"] else "Close loop (ends %.1f m apart)" % state["gap_m"]
	if not state["closed"]:
		return "Open loop (ends %.1f m apart)" % state["gap_m"]
	return "Open loop"


func refresh() -> void:
	var state: Dictionary = session.loop_state()
	loop_button.text = loop_text(state)
	# Closing needs the ends to meet; opening is always allowed.
	loop_button.disabled = not state["wanted"] and not state["can_close"]
	var shape := "circuit" if state["closed"] else "open"
	length_label.text = "Length: %.0f m (%s)" % [session.length_m(), shape]
	for field: Dictionary in session.layout_fields():
		rows[field["name"]].update(field)
