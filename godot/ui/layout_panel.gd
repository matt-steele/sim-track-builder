## Whole-track settings: one width for every element (TRK-2), the rotation
## (TRK-18), closing the layout into a circuit (TRK-12) or auto-closing it when its
## ends are far apart (T-014), reversing the driving direction, and the lap length.
extends "res://ui/panel.gd"

const FieldRow := preload("res://ui/field_row.gd")

var length_label := Label.new()
var loop_button := Button.new()
var auto_close_button := Button.new()
var reverse_button := Button.new()
## The field rows, by field name.
var rows := {}


func _build() -> void:
	add_child(heading("Track"))
	add_child(length_label)
	loop_button.pressed.connect(toggle_loop)
	add_child(loop_button)
	auto_close_button.text = "Auto-close"
	auto_close_button.tooltip_text = "Join the ends with a corner, a straight and a corner, then close the circuit. Undo removes them."
	auto_close_button.pressed.connect(auto_close)
	add_child(auto_close_button)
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


## Closes an open layout, adding the elements that join its ends when they are far apart.
func auto_close() -> bool:
	return report(session.auto_close())


## Reverses the driving direction; the road stays where it is.
func reverse_direction() -> bool:
	return report(session.reverse_direction())


## The loop button's words for a loop state.
static func loop_text(state: Dictionary) -> String:
	if not state["wanted"]:
		return "Close loop" if state["can_close"] else Units.convert_text("Close loop (ends %.1f m apart)" % state["gap_m"])
	if not state["closed"]:
		return Units.convert_text("Open loop (ends %.1f m apart)" % state["gap_m"])
	return "Open loop"


func refresh() -> void:
	var state: Dictionary = session.loop_state()
	loop_button.text = loop_text(state)
	# Closing needs the ends to meet; opening is always allowed.
	loop_button.disabled = not state["wanted"] and not state["can_close"]
	# Auto-close is for ends too far apart for the loop button; a closed track hides it.
	auto_close_button.visible = session.can_auto_close()
	auto_close_button.disabled = state["can_close"]
	var shape := "circuit" if state["closed"] else "open"
	length_label.text = Units.convert_text("Length: %.0f m (%s)" % [session.length_m(), shape])
	for field: Dictionary in session.layout_fields():
		rows[field["name"]].update(field)
