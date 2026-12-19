## The markers above the camera's scrub bar (STBG-24): a tick for each place worth jumping
## to along the route (start line, sector lines, corner starts, pit entry, numbered boxes, speed limit, pit
## exit), pit ones in yellow, sectors red and corners blue. Only drawing and the maths for where a tick sits; `drive_bar.gd` owns it.
extends Control

## Colour of a pit marker, a sector line, a corner start and any other marker.
const PIT_COLOUR := Color("f2c230")
const SECTOR_COLOUR := Color("e0664f")
const CORNER_COLOUR := Color("5fb0e8")
const OTHER_COLOUR := Color("9aa4b2")
## Height of the strip, a tick's length and its width, pixels.
const STRIP_HEIGHT_PX := 22.0
const TICK_LENGTH_PX := 6.0
const TICK_WIDTH_PX := 1.0
## Space either end of the strip the scrub bar's grabber needs, pixels.
const END_INSET_PX := 8.0
## Closest two labels may sit, pixels; a label that would crowd the last is left out.
const MIN_LABEL_GAP_PX := 22.0
## Label font size, pixels, and its gap above the tick.
const LABEL_SIZE_PX := 10
const LABEL_RISE_PX := 8.0

## The route's markers, each `{s, kind, label, pit}`, and its length in metres.
var markers: Array = []
var length := 0.0


func _init() -> void:
	custom_minimum_size.y = STRIP_HEIGHT_PX
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Shows `new_markers` along a route of `route_length` metres.
func set_markers(new_markers: Array, route_length: float) -> void:
	markers = new_markers
	length = route_length
	queue_redraw()


## Where a place `s` metres along sits across a strip `width` pixels wide.
func x_for(s: float, width: float) -> float:
	var span := maxf(width - 2.0 * END_INSET_PX, 0.0)
	var fraction := clampf(s / length, 0.0, 1.0) if length > 0.0 else 0.0
	return END_INSET_PX + fraction * span


## The indices of the markers whose label is drawn at `width` pixels: each one far enough
## from the last drawn label.
func labelled(width: float) -> Array[int]:
	var shown: Array[int] = []
	var last_x := -INF
	for i in markers.size():
		var x := x_for(float(markers[i]["s"]), width)
		if x - last_x >= MIN_LABEL_GAP_PX:
			shown.append(i)
			last_x = x
	return shown


## The colour a marker `m` is drawn in, by what it marks.
func colour_for(m: Dictionary) -> Color:
	if m["pit"]:
		return PIT_COLOUR
	match m["kind"]:
		"sector":
			return SECTOR_COLOUR
		"corner":
			return CORNER_COLOUR
	return OTHER_COLOUR


func _draw() -> void:
	var font := ThemeDB.fallback_font
	var labels := labelled(size.x)
	for i in markers.size():
		var m: Dictionary = markers[i]
		var x := x_for(float(m["s"]), size.x)
		var colour := colour_for(m)
		draw_line(Vector2(x, size.y - TICK_LENGTH_PX), Vector2(x, size.y), colour, TICK_WIDTH_PX)
		if i in labels:
			draw_string(font, Vector2(x - LABEL_SIZE_PX, size.y - TICK_LENGTH_PX - LABEL_RISE_PX + LABEL_SIZE_PX),
				str(m["label"]), HORIZONTAL_ALIGNMENT_LEFT, -1.0, LABEL_SIZE_PX, colour)
