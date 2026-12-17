## Draws a kerb's cross-section, road edge on the left and the kerb's outer edge on the
## right, and edits it: drag a point, click empty space to add one, right-click a point
## to remove it (T-232). The two edges stay flush with the ground, so only the points
## between them move. Points are `Vector2(across, rise)`, each 0 to 1.
extends Control

const EditorTheme := preload("res://ui/editor_theme.gd")

## Points changed by the user; the full list, in order across.
signal points_changed(points: PackedVector2Array)

## Height of the drawing, pixels, and the margin kept round it.
const EDITOR_HEIGHT := 90.0
const MARGIN := 8.0
## How near a click must be to a point to take it, pixels, and the size it is drawn at.
const GRAB_RADIUS := 9.0
const POINT_RADIUS := 4.0
## Smallest gap between two points across the kerb, as a share of its width.
const MIN_GAP := 0.02
const LINE_WIDTH := 2.0

## The points between the edges, in order across.
var points := PackedVector2Array()
## The most points allowed (from the core).
var max_points := 12
## The point being dragged, or -1.
var _dragging := -1


func _init() -> void:
	custom_minimum_size = Vector2(0.0, EDITOR_HEIGHT)
	mouse_filter = Control.MOUSE_FILTER_STOP


## Shows `new_points` (not a change by the user, so nothing is emitted).
func show_points(new_points: PackedVector2Array) -> void:
	if _dragging < 0:
		points = new_points
		queue_redraw()


## Where a point sits on the control, pixels.
func to_pixel(point: Vector2) -> Vector2:
	var inner := size - Vector2.ONE * 2.0 * MARGIN
	return Vector2(MARGIN + point.x * inner.x, MARGIN + (1.0 - point.y) * inner.y)


## The point a position on the control stands for: across and rise, each held to 0 to 1.
func from_pixel(pixel: Vector2) -> Vector2:
	var inner := size - Vector2.ONE * 2.0 * MARGIN
	var across := (pixel.x - MARGIN) / maxf(inner.x, 1.0)
	var rise := 1.0 - (pixel.y - MARGIN) / maxf(inner.y, 1.0)
	return Vector2(clampf(across, MIN_GAP, 1.0 - MIN_GAP), clampf(rise, 0.0, 1.0))


## The index of the point within GRAB_RADIUS of `pixel`, or -1.
func point_at(pixel: Vector2) -> int:
	for i in points.size():
		if to_pixel(points[i]).distance_to(pixel) <= GRAB_RADIUS:
			return i
	return -1


## Adds a point at `pixel` (when there is room) and returns its index, or -1.
func add_at(pixel: Vector2) -> int:
	if points.size() >= max_points:
		return -1
	var added := from_pixel(pixel)
	var index := 0
	while index < points.size() and points[index].x < added.x:
		index += 1
	points.insert(index, added)
	points_changed.emit(points)
	queue_redraw()
	return index


## Moves point `index` to `pixel`, keeping it between its neighbours.
func move_to(index: int, pixel: Vector2) -> void:
	var moved := from_pixel(pixel)
	var low := points[index - 1].x + MIN_GAP if index > 0 else MIN_GAP
	var high := points[index + 1].x - MIN_GAP if index + 1 < points.size() else 1.0 - MIN_GAP
	moved.x = clampf(moved.x, low, maxf(low, high))
	points[index] = moved
	points_changed.emit(points)
	queue_redraw()


## Removes point `index`.
func remove_at(index: int) -> void:
	points.remove_at(index)
	points_changed.emit(points)
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var hit := point_at(event.position)
		if event.button_index == MOUSE_BUTTON_LEFT and event.pressed:
			_dragging = hit if hit >= 0 else add_at(event.position)
		elif event.button_index == MOUSE_BUTTON_LEFT:
			_dragging = -1
		elif event.button_index == MOUSE_BUTTON_RIGHT and event.pressed and hit >= 0:
			remove_at(hit)
	elif event is InputEventMouseMotion and _dragging >= 0:
		move_to(_dragging, event.position)


func _draw() -> void:
	# The ground line, then the profile through its points and both flush edges.
	var line := PackedVector2Array([to_pixel(Vector2(0.0, 0.0))])
	for point in points:
		line.append(to_pixel(point))
	line.append(to_pixel(Vector2(1.0, 0.0)))
	draw_line(to_pixel(Vector2(0.0, 0.0)), to_pixel(Vector2(1.0, 0.0)), EditorTheme.COLOUR_TEXT_MUTED, 1.0)
	draw_polyline(line, EditorTheme.COLOUR_ACCENT, LINE_WIDTH)
	for point in points:
		draw_circle(to_pixel(point), POINT_RADIUS, EditorTheme.COLOUR_ACCENT)
