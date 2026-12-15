## Where the Elevation view draws each elevation point's handles, and which handle
## or element band a pixel is on (T-052). A linked point has one knob at its
## height; a split point has a knob for each edge, set a little apart so both can
## be grabbed, and a centre knob that moves both while keeping the banking. Every
## point also has a slide arrow on the distance axis. Pure geometry, no drawing.
extends RefCounted

const SideScale := preload("res://ui/elevation/side_scale.gd")

## Part names, as TrackSession.set_elevation_height takes edges, plus the slide arrow.
const PART_BOTH := "both"
const PART_LEFT := "left"
const PART_RIGHT := "right"
const PART_SLIDE := "slide"
## Knob radius and how far a split point's edge knobs sit either side, pixels.
const KNOB_RADIUS_PX := 7.0
const EDGE_OFFSET_PX := 9.0
## The slide arrow's size and how far below the plot it sits, pixels.
const ARROW_PX := 9.0
const ARROW_DROP_PX := 2.0
## A press counts within this many pixels of a knob or arrow centre.
const PICK_PX := 10.0
## The element band under the plot: gap above it and its height, pixels.
const BAND_GAP_PX := 14.0
const BAND_PX := 18.0


## Each handle of each point as `{id, part, at: Vector2, height_m}`, drawn order.
static func handles(points: Array, scale: SideScale) -> Array:
	var out: Array = []
	var base_y := scale.plot_rect().end.y + ARROW_DROP_PX + ARROW_PX / 2.0
	for p: Dictionary in points:
		var s: float = p["s"]
		var mean: float = (p["left_m"] + p["right_m"]) / 2.0
		var centre := scale.to_pixel(s, mean)
		out.append({"id": p["id"], "part": PART_SLIDE, "at": Vector2(centre.x, base_y), "height_m": mean})
		if not p["linked"]:
			var left := scale.to_pixel(s, p["left_m"]) - Vector2(EDGE_OFFSET_PX, 0.0)
			var right := scale.to_pixel(s, p["right_m"]) + Vector2(EDGE_OFFSET_PX, 0.0)
			out.append({"id": p["id"], "part": PART_LEFT, "at": left, "height_m": p["left_m"]})
			out.append({"id": p["id"], "part": PART_RIGHT, "at": right, "height_m": p["right_m"]})
		out.append({"id": p["id"], "part": PART_BOTH, "at": centre, "height_m": mean})
	return out


## The handle nearest `pixel` within PICK_PX, or empty; later handles win ties, as
## they are drawn on top.
static func handle_at(pixel: Vector2, points: Array, scale: SideScale) -> Dictionary:
	var best := {}
	var best_d := PICK_PX
	for h: Dictionary in handles(points, scale):
		var d: float = pixel.distance_to(h["at"])
		if d <= best_d:
			best = h
			best_d = d
	return best


## The element band's rectangle for a span from `from_s` to `to_s` metres, clipped to the plot.
static func band_rect(from_s: float, to_s: float, scale: SideScale) -> Rect2:
	var plot := scale.plot_rect()
	var y := plot.end.y + BAND_GAP_PX
	var x0 := clampf(scale.to_pixel(from_s, 0.0).x, plot.position.x, plot.end.x)
	var x1 := clampf(scale.to_pixel(to_s, 0.0).x, plot.position.x, plot.end.x)
	return Rect2(x0, y, maxf(x1 - x0, 0.0), BAND_PX)


## The index of the element whose band holds `pixel`, or -1; `spans` are
## `Vector3(index, start, end)` as TrackSession.element_spans() gives them.
static func span_at(pixel: Vector2, spans: PackedVector3Array, scale: SideScale) -> int:
	for span in spans:
		if band_rect(span.y, span.z, scale).has_point(pixel):
			return int(span.x)
	return -1
