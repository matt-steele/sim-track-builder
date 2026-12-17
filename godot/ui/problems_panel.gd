## The problems list (T-256, T-258): what would stop an export, flagged as soon as an
## edit makes it so. Each problem is a button; pressing it asks the map to centre on
## the place. The panel hides itself while the track has no problems.
extends "res://ui/panel.gd"

## The heading over the list, with the count appended.
const HEADING_TEXT := "Export problems"
## The tooltip of a problem's button.
const ROW_TIP := "Centre the map on this problem."

## A problem's button was pressed; `point` is its place on the map, in metres.
signal located(point: Vector2)

var heading_label := Label.new()
## Holds one button per problem.
var rows := VBoxContainer.new()


func _build() -> void:
	heading_label.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	add_child(heading_label)
	add_child(rows)


## The heading's words for `count` problems.
static func heading_text(count: int) -> String:
	return "%s (%d)" % [HEADING_TEXT, count]


## The map point of a problem from `TrackSession.export_problems`, or null without a place.
static func place_of(problem: Dictionary) -> Variant:
	if not problem.get("has_place", false):
		return null
	return Vector2(problem["x"], problem["y"])


## Shows one button for each of the session's current problems, and hides the panel when
## there are none.
func refresh() -> void:
	# Free the old buttons now, so a refresh in the same frame does not stack rows.
	for row in rows.get_children():
		rows.remove_child(row)
		row.queue_free()
	var problems: Array = session.export_problems()
	visible = not problems.is_empty()
	heading_label.text = heading_text(problems.size())
	for problem: Dictionary in problems:
		rows.add_child(_row(problem))


## A flat, left-aligned button for `problem` that centres the map on its place.
func _row(problem: Dictionary) -> Button:
	var button := Button.new()
	button.text = Units.convert_text(problem["message"])
	button.flat = true
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.tooltip_text = ROW_TIP
	var place: Variant = place_of(problem)
	button.disabled = place == null
	if place != null:
		button.pressed.connect(locate.bind(place))
	return button


## Asks the map to centre on `point`.
func locate(point: Vector2) -> void:
	located.emit(point)
