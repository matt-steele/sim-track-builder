## Live preview of a sign face (T-269): the paper colour with the text drawn in stroke
## lettering in the ink colour, exactly the strokes the core exports (NFR-18), so what the
## person sees is what the export carries.
extends Control

## Share of the preview's size kept clear round the lettering.
const PADDING_SHARE := 0.12
## Line width as a share of the lettering's height.
const STROKE_SHARE := 0.11
## Least height the preview takes, pixels.
const MIN_HEIGHT := 64.0

## The lettering as TrackSession.sign_strokes gives it: {lines, width}.
var strokes := {"lines": [], "width": 0.0}
var ink := Color.BLACK
var paper := Color.WHITE


func _init() -> void:
	custom_minimum_size = Vector2(0.0, MIN_HEIGHT)


## Shows `text` in `ink_hex` on `paper_hex` (both `#rrggbb`).
func show_face(text: String, ink_hex: String, paper_hex: String) -> void:
	strokes = TrackSession.sign_strokes(text)
	ink = Color.html(ink_hex)
	paper = Color.html(paper_hex)
	queue_redraw()


## How to place lettering `text_width` glyph heights wide in `area` pixels: its glyph
## height in pixels (`scale`) and its top-left corner (`origin`). Empty text gets the
## whole height so a blank face still previews.
static func fit(text_width: float, area: Vector2) -> Dictionary:
	var inner := area * (1.0 - 2.0 * PADDING_SHARE)
	var scale_px := inner.y
	if text_width > 0.0:
		scale_px = minf(inner.y, inner.x / text_width)
	scale_px = maxf(scale_px, 0.0)
	var origin := (area - Vector2(text_width * scale_px, scale_px)) / 2.0
	return {"scale": scale_px, "origin": origin}


## The polylines to draw in an area of `area` pixels: each `{points, width}` in pixels.
func drawn_lines(area: Vector2) -> Array:
	var place := fit(strokes["width"], area)
	var scale_px: float = place["scale"]
	var lines := []
	for line: PackedVector2Array in strokes["lines"]:
		var points := PackedVector2Array()
		for p in line:
			points.append(place["origin"] + p * scale_px)
		lines.append({"points": points, "width": maxf(1.0, scale_px * STROKE_SHARE)})
	return lines


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), paper)
	for line: Dictionary in drawn_lines(size):
		draw_polyline(line["points"], ink, line["width"], true)
