## The long-section strip on the Elevation card (T-018): the road's centre height
## round the lap as a line, with a tick at each elevation point and the selected
## one highlighted. It only draws; the heights come from TrackSession.long_section.
extends Control

const EditorTheme := preload("res://ui/editor_theme.gd")

## Height samples along the lap; enough for a smooth line at card width.
const SAMPLES := 160
## Strip height, pixels, and padding inside it.
const HEIGHT_PX := 72.0
const PADDING_PX := 6.0
## The smallest height range drawn, metres, so a flat or gentle track sits mid-strip
## instead of magnifying centimetres into hills.
const MIN_RANGE_M := 4.0
## Line widths, pixels.
const LINE_PX := 2.0
const TICK_PX := 1.0
const SELECTED_TICK_PX := 2.0
## Colours.
const COLOUR_BACK := EditorTheme.COLOUR_CONTROL
const COLOUR_LINE := EditorTheme.COLOUR_ACCENT
const COLOUR_TICK := EditorTheme.COLOUR_TEXT_MUTED
const COLOUR_SELECTED := Color(1.0, 0.85, 0.3)

## `Vector2(distance, height)` samples, metres.
var profile := PackedVector2Array()
## Distances of the elevation points, metres, and the selected one (negative for none).
var ticks := PackedFloat32Array()
var selected_s := -1.0


func _init() -> void:
	custom_minimum_size.y = HEIGHT_PX
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Reads the profile from `session` and the ticks from `points`; `selected_id` is highlighted.
func show_profile(session: TrackSession, points: Array, selected_id: String) -> void:
	profile = session.long_section(SAMPLES)
	ticks = PackedFloat32Array()
	selected_s = -1.0
	for point: Dictionary in points:
		ticks.append(point["s"])
		if point["id"] == selected_id:
			selected_s = point["s"]
	queue_redraw()


## The drawn height range `[low, high]`, metres, at least MIN_RANGE_M tall.
func height_range() -> Vector2:
	var low := INF
	var high := -INF
	for p in profile:
		low = minf(low, p.y)
		high = maxf(high, p.y)
	if profile.is_empty():
		low = 0.0
		high = 0.0
	var spare := maxf(MIN_RANGE_M - (high - low), 0.0) / 2.0
	return Vector2(low - spare, high + spare)


## The pixel for `Vector2(distance, height)` inside a strip of `area` pixels.
func to_pixel(p: Vector2, area: Vector2) -> Vector2:
	var length := profile[profile.size() - 1].x if profile.size() > 1 else 1.0
	var heights := height_range()
	var inner := area - Vector2.ONE * PADDING_PX * 2.0
	var x := PADDING_PX + inner.x * p.x / maxf(length, 1e-6)
	var y := PADDING_PX + inner.y * (1.0 - (p.y - heights.x) / (heights.y - heights.x))
	return Vector2(x, y)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), COLOUR_BACK)
	if profile.size() < 2:
		return
	var line := PackedVector2Array()
	for p in profile:
		line.append(to_pixel(p, size))
	draw_polyline(line, COLOUR_LINE, LINE_PX, true)
	for s in ticks:
		var x := to_pixel(Vector2(s, 0.0), size).x
		var is_selected := is_equal_approx(s, selected_s)
		var colour := COLOUR_SELECTED if is_selected else COLOUR_TICK
		draw_line(Vector2(x, 0.0), Vector2(x, size.y), colour, SELECTED_TICK_PX if is_selected else TICK_PX)
