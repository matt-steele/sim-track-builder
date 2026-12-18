## Whole-track settings: one width for every element (TRK-2), the rotation
## (TRK-18), closing the layout into a circuit (TRK-12) or auto-closing it when its
## ends are far apart (T-014), marking it point-to-point (an A-to-B track with separate
## start and finish lines, T-071), reversing the driving direction, and the lap length.
extends "res://ui/panel.gd"

const FieldRow := preload("res://ui/field_row.gd")
const FieldGroup := preload("res://ui/field_group.gd")

## The point-to-point switch's label and what it does.
const POINT_TO_POINT_TEXT := "Point-to-point"
const POINT_TO_POINT_TIP := "An A-to-B track such as a hill climb or sprint: it exports with a start gate near the first end and a finish gate before the last, and no lap. Turning it on opens a closed circuit."

## The white edge line switch's label and what it does (T-231).
const EDGE_LINES_TEXT := "White edge line"
const EDGE_LINES_TIP := "Paints the 5 inch white line along both edges of the racing surface, as every competition circuit has. Turn it off for a club track without it."

## The section headings and what each section is for (T-220). Each section sits under a divider.
const TRACK_WIDTH_TEXT := "Track width"
const TRACK_WIDTH_TIP := "One width applied to every element of the track."
const ROAD_BRIDGE_TEXT := "Bridge"
const ROAD_BRIDGE_TIP := "Where one stretch of road passes over another, the upper one gets a deck slab, parapets, abutments and, if you set a spacing, piers. A size of 0 leaves that part out."
const ROAD_TUNNEL_TEXT := "Tunnel"
const ROAD_TUNNEL_TIP := "Give the tunnel a wall thickness and the lower road is roofed and walled in under the bridge deck."

## The field name of the whole-track width row, which sits in the Track width section.
const ALL_WIDTHS_FIELD := "allWidthsM"
## Tunnel field names start with this; the rest of the combined bridge list is the bridge's.
const TUNNEL_FIELD_PREFIX := "tunnel"

## The button that moves a far pit lane to the start line.
const PIT_TO_START_TEXT := "Move pit lane to the start"

## A successful edit that deserves a line of explanation (U-07), such as what Auto-close added.
signal noticed(message: String)

var length_label := Label.new()
## Says how far apart the ends are while they do not meet, in words of its own so the loop
## button always reads as its action (B-02).
var gap_label := Label.new()
var loop_button := Button.new()
var auto_close_button := Button.new()
## Marks the layout point-to-point (T-071).
var point_to_point_box := CheckBox.new()
## Paints the white edge line along the road (T-231).
var edge_lines_box := CheckBox.new()
var reverse_button := Button.new()
## Warns that the pit lane is far from the start line (B-08); hidden while it is near.
var pit_warning := Label.new()
## Moves the pit lane to the start line; shown with the warning.
var pit_to_start_button := Button.new()
## The field rows, by field name.
var rows := {}
## The bridge settings (T-220), built from the extension's field list.
var road_bridge_fields: VBoxContainer = FieldGroup.new()
## The tunnel settings, the tunnel part of the same list.
var road_tunnel_fields: VBoxContainer = FieldGroup.new()


func _build() -> void:
	add_child(heading("Track"))
	add_child(length_label)
	loop_button.pressed.connect(toggle_loop)
	add_child(loop_button)
	reserve_lines(gap_label)
	add_child(gap_label)
	auto_close_button.text = "Auto-close"
	auto_close_button.tooltip_text = "Join the ends with a corner, a straight and a corner, then close the circuit. Again re-solves the ones it made. Undo removes them."
	auto_close_button.pressed.connect(auto_close)
	add_child(auto_close_button)
	point_to_point_box.text = POINT_TO_POINT_TEXT
	point_to_point_box.tooltip_text = POINT_TO_POINT_TIP
	point_to_point_box.toggled.connect(set_point_to_point)
	add_child(point_to_point_box)
	edge_lines_box.text = EDGE_LINES_TEXT
	edge_lines_box.tooltip_text = EDGE_LINES_TIP
	edge_lines_box.toggled.connect(set_edge_lines)
	add_child(edge_lines_box)
	reverse_button.text = "Reverse direction"
	reverse_button.tooltip_text = "Drive the same road the other way: the arrows on the map show the direction."
	reverse_button.pressed.connect(reverse_direction)
	add_child(reverse_button)
	_build_pit_warning()
	# Step 1: one row per layout field; the width row waits for its own section.
	for field: Dictionary in session.layout_fields():
		var row: VBoxContainer = FieldRow.new()
		row.configure(field)
		row.changed.connect(set_layout_field)
		rows[field["name"]] = row
		if field["name"] != ALL_WIDTHS_FIELD:
			add_child(row)
	# Step 2: the divided sections.
	_add_section(TRACK_WIDTH_TEXT, TRACK_WIDTH_TIP, rows.get(ALL_WIDTHS_FIELD))
	_add_section(ROAD_BRIDGE_TEXT, ROAD_BRIDGE_TIP, road_bridge_fields)
	_add_section(ROAD_TUNNEL_TEXT, ROAD_TUNNEL_TIP, road_tunnel_fields)
	road_bridge_fields.changed.connect(set_road_bridge_field)
	road_tunnel_fields.changed.connect(set_road_bridge_field)


## Adds a divider, a heading (explained by `tip`) and `content` as one section.
func _add_section(title: String, tip: String, content: Control) -> void:
	add_child(HSeparator.new())
	var label := heading(title)
	label.tooltip_text = tip
	label.mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(label)
	add_child(content)


## The fields of the combined bridge and tunnel list that are the tunnel's (`tunnel` true) or the bridge's.
static func split_fields(fields: Array, tunnel: bool) -> Array:
	return fields.filter(func(f: Dictionary) -> bool: return String(f["name"]).begins_with(TUNNEL_FIELD_PREFIX) == tunnel)


## Sets one of the road bridge's settings (one undo step per drag).
func set_road_bridge_field(field_name: String, value: Variant) -> bool:
	return report(session.set_road_bridge_field(field_name, value))


## The warning about a far pit lane and the button that fixes it, both hidden until needed.
func _build_pit_warning() -> void:
	pit_warning.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	pit_warning.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	pit_warning.visible = false
	add_child(pit_warning)
	pit_to_start_button.text = PIT_TO_START_TEXT
	pit_to_start_button.tooltip_text = "Slide the whole pit lane along the track so its middle sits at the start line."
	pit_to_start_button.visible = false
	pit_to_start_button.pressed.connect(move_pit_to_start)
	add_child(pit_to_start_button)


## Moves the pit lane to the start line (one undo step).
func move_pit_to_start() -> bool:
	return report(session.move_pit_to_start())


## Sets a whole-track setting.
func set_layout_field(field_name: String, value: Variant) -> bool:
	return report(session.set_layout_field(field_name, value))


## Closes the layout, or opens it again. Closing an open layout whose ends do not meet
## joins them with new elements, as Auto-close does (T-101), so the button always works.
func toggle_loop() -> bool:
	var state: Dictionary = session.loop_state()
	if not state["wanted"] and not state["can_close"]:
		return auto_close()
	return report(session.set_closed(not state["wanted"]))


## Closes an open layout, adding the elements that join its ends when they are far apart
## (and replacing those an earlier Auto-close made). Says what was added.
func auto_close() -> bool:
	var result: Dictionary = session.auto_close()
	if not report(result["error"]):
		return false
	if result["notice"] != "":
		noticed.emit(result["notice"])
	return true


## Marks the layout point-to-point, or back to a lap layout (one undo step). A
## refused change puts the switch back as it was.
func set_point_to_point(on: bool) -> bool:
	var done := report(session.set_point_to_point(on))
	if not done:
		point_to_point_box.set_pressed_no_signal(session.is_point_to_point())
	return done


## Turns the white edge line on or off (one undo step). A refused change puts the switch
## back as it was.
func set_edge_lines(on: bool) -> bool:
	var done := report(session.set_edge_lines(on))
	if not done:
		edge_lines_box.set_pressed_no_signal(session.edge_lines())
	return done


## Reverses the driving direction; the road stays where it is.
func reverse_direction() -> bool:
	return report(session.reverse_direction())


## The loop button's words for a loop state: always the action a press does.
static func loop_text(state: Dictionary) -> String:
	return "Open loop" if state["wanted"] else "Close loop"


## What the length label calls the layout's shape.
static func shape_text(state: Dictionary) -> String:
	if state.get("point_to_point", false):
		return "point-to-point"
	return "circuit" if state["closed"] else "open"


## What to tell about the ends of a loop that does not meet, or "" when they meet. A
## point-to-point track's ends are meant to be apart, so it tells instead why the
## track cannot be exported yet (its `problem`), if anything.
static func gap_text(state: Dictionary) -> String:
	if state.get("point_to_point", false):
		var problem: String = state.get("problem", "")
		return "Can't export yet: " + problem + "." if problem != "" else ""
	if state["closed"] or (not state["wanted"] and state["can_close"]):
		return ""
	var apart := Units.convert_text("Ends %.1f m apart, %.0f° off." % [state["gap_m"], state["gap_deg"]])
	if state["wanted"]:
		return "Loop no longer closes. " + apart + " Auto-close joins them without bending the track."
	return apart + " Close loop adds elements to join them."


func refresh() -> void:
	var warning := Units.convert_text(session.pit_start_warning())
	pit_warning.text = warning
	pit_warning.visible = warning != ""
	pit_to_start_button.visible = warning != ""
	var state: Dictionary = session.loop_state()
	state["point_to_point"] = session.is_point_to_point()
	state["problem"] = session.point_to_point_problem()
	loop_button.text = loop_text(state)
	gap_label.text = gap_text(state)
	gap_label.visible = gap_label.text != ""
	# Auto-close is for open layouts; a closed track hides it.
	auto_close_button.visible = session.can_auto_close()
	point_to_point_box.set_pressed_no_signal(state["point_to_point"])
	edge_lines_box.set_pressed_no_signal(session.edge_lines())
	var combined: Array = session.road_bridge_fields()
	road_bridge_fields.show_fields(split_fields(combined, false))
	road_tunnel_fields.show_fields(split_fields(combined, true))
	length_label.text = Units.convert_text("Length: %.0f m (%s)" % [session.length_m(), shape_text(state)])
	for field: Dictionary in session.layout_fields():
		rows[field["name"]].update(field)
