## The cross-section editor in the Road profile inspector: the selected slice's
## curve from the left edge to the right edge, with its points. Press a point to
## select it and drag to move it; double-click the strip to add a point there. Heights
## are drawn exaggerated so a 2% crown is visible. The control only reports what the
## user did; the inspector makes the edits.
extends Control

## Point `index` was pressed.
signal point_selected(index: int)
## Point `index` was dragged to `u` across and height `h` (fraction of the half-width, from the pivot).
signal point_moved(index: int, u: float, h: float)
## The strip was double-clicked at `u` across.
signal point_added(u: float)

const EditorTheme := preload("res://ui/editor_theme.gd")

## Strip height and padding inside it, pixels.
const HEIGHT_PX := 150.0
const PADDING_PX := 16.0
## Point radius and how close a press must be to pick one, pixels.
const POINT_RADIUS_PX := 6.0
const PICK_RADIUS_PX := 10.0
## Line widths, pixels.
const CURVE_PX := 2.5
const AXIS_PX := 1.0
const OUTLINE_PX := 2.0
## Segments in a point's outline circle.
const ARC_SEGMENTS := 20
## Labels under the strip, and their size.
const LABELS := ["left edge", "centre", "right edge"]
const LABEL_FONT_PX := 11
## How much of each label sits left of its spot (left-aligned, centred, right-aligned), and its inset from the bottom, pixels.
const LABEL_ANCHORS := [0.0, 0.5, 1.0]
const LABEL_INSET_PX := 4.0
## Colours.
const COLOUR_BACK := EditorTheme.COLOUR_CONTROL
const COLOUR_AXIS := EditorTheme.COLOUR_TEXT_MUTED
const COLOUR_CURVE := Color(0.87, 0.9, 0.93)
const COLOUR_POINT := EditorTheme.COLOUR_ACCENT
const COLOUR_POINT_FILL := Color(0.12, 0.14, 0.18)

## The slice's points and its sampled curve, as `Vector2(u, h)`.
var points := PackedVector2Array()
var curve := PackedVector2Array()
## The selected point's index, or -1.
var selected := -1
## The highest height drawn (either way), fraction of the half-width.
var max_height := 0.12
## The point being dragged, or -1.
var _drag := -1


func _init() -> void:
	custom_minimum_size.y = HEIGHT_PX
	mouse_filter = Control.MOUSE_FILTER_STOP


## Shows `new_points` and `new_curve` with point `selected_index` highlighted.
func show_curve(new_points: PackedVector2Array, new_curve: PackedVector2Array, selected_index: int) -> void:
	points = new_points
	curve = new_curve
	selected = selected_index
	queue_redraw()


## The pixel position of `u`, `h`.
func to_pixel(u: float, h: float) -> Vector2:
	var width := size.x - 2.0 * PADDING_PX
	var half_height := size.y / 2.0 - PADDING_PX
	return Vector2(PADDING_PX + (u + 1.0) / 2.0 * width, size.y / 2.0 - h / max_height * half_height)


## The `Vector2(u, h)` of `pixel`.
func from_pixel(pixel: Vector2) -> Vector2:
	var width := maxf(size.x - 2.0 * PADDING_PX, 1.0)
	var half_height := maxf(size.y / 2.0 - PADDING_PX, 1.0)
	return Vector2((pixel.x - PADDING_PX) / width * 2.0 - 1.0, (size.y / 2.0 - pixel.y) / half_height * max_height)


## The index of the point under `pixel`, or -1.
func point_under(pixel: Vector2) -> int:
	var best := -1
	var best_distance := PICK_RADIUS_PX
	for k in points.size():
		var distance := to_pixel(points[k].x, points[k].y).distance_to(pixel)
		if distance <= best_distance:
			best = k
			best_distance = distance
	return best


func _gui_input(event: InputEvent) -> void:
	handle_input(event)


## Presses pick or add points, motions drag them. Returns true if the event was used.
func handle_input(event: InputEvent) -> bool:
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_LEFT:
		if button.pressed and button.double_click and point_under(button.position) < 0:
			point_added.emit(from_pixel(button.position).x)
			return true
		_drag = point_under(button.position) if button.pressed else -1
		if _drag >= 0:
			point_selected.emit(_drag)
		return true
	var motion := event as InputEventMouseMotion
	if motion != null and _drag >= 0:
		var at := from_pixel(motion.position)
		point_moved.emit(_drag, at.x, at.y)
		return true
	return false


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), COLOUR_BACK)
	draw_line(to_pixel(-1.0, 0.0), to_pixel(1.0, 0.0), COLOUR_AXIS, AXIS_PX)
	if curve.size() >= 2:
		var line := PackedVector2Array()
		for p in curve:
			line.append(to_pixel(p.x, p.y))
		draw_polyline(line, COLOUR_CURVE, CURVE_PX, true)
	for k in points.size():
		var at := to_pixel(points[k].x, points[k].y)
		draw_circle(at, POINT_RADIUS_PX, COLOUR_POINT if k == selected else COLOUR_POINT_FILL)
		draw_arc(at, POINT_RADIUS_PX, 0.0, TAU, ARC_SEGMENTS, COLOUR_POINT, OUTLINE_PX, true)
	var font := get_theme_default_font()
	for k in LABELS.size():
		var x := PADDING_PX + k * (size.x - 2.0 * PADDING_PX) / (LABELS.size() - 1)
		var text_width := font.get_string_size(LABELS[k], HORIZONTAL_ALIGNMENT_LEFT, -1, LABEL_FONT_PX).x
		var left: float = x - text_width * LABEL_ANCHORS[k]
		draw_string(font, Vector2(left, size.y - LABEL_INSET_PX), LABELS[k], HORIZONTAL_ALIGNMENT_LEFT, -1, LABEL_FONT_PX, COLOUR_AXIS)
