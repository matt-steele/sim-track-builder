## Draws the Elevation view onto a CanvasItem (T-052): the grid with height and
## distance labels, the element band, the road's left edge, centre and right edge
## lines, the start line, and each elevation point's handles. Only draws; the
## numbers come from SideScale and SideKnobs.
extends RefCounted

const EditorTheme := preload("res://ui/editor_theme.gd")
const SideScale := preload("res://ui/elevation/side_scale.gd")
const SideKnobs := preload("res://ui/elevation/side_knobs.gd")

## Colours: plot back, grid, the three road lines and the fill under the centre.
const COLOUR_PLOT := EditorTheme.COLOUR_CONTROL
const COLOUR_GRID := EditorTheme.COLOUR_BORDER
const COLOUR_LABEL := EditorTheme.COLOUR_TEXT_MUTED
const COLOUR_LEFT := Color(0.35, 0.66, 0.9)
const COLOUR_RIGHT := Color(0.45, 0.82, 0.5)
const COLOUR_CENTRE := EditorTheme.COLOUR_TEXT
const COLOUR_FILL := Color(0.3, 0.36, 0.45, 0.35)
## Element band colours: two alternating, and the selected element's.
const COLOUR_BAND_A := EditorTheme.COLOUR_CONTROL_HOVER
const COLOUR_BAND_B := EditorTheme.COLOUR_CARD
const COLOUR_BAND_SELECTED := EditorTheme.COLOUR_ACCENT
## The start line and its label.
const COLOUR_START := Color(0.95, 0.95, 0.95)
const START_TEXT := "S/F"
## Point handles at rest and selected (as in the 3D preview), and their outline.
const COLOUR_KNOB := Color(0.95, 0.55, 0.2)
const COLOUR_KNOB_SELECTED := Color(1.0, 0.85, 0.3)
const COLOUR_OUTLINE := EditorTheme.COLOUR_CANVAS
## Line widths, pixels.
const ROAD_PX := 2.0
const GRID_PX := 1.0
const GUIDE_PX := 1.0
const OUTLINE_PX := 2.0
## Label font size and padding, pixels; the smallest band that gets a label.
const FONT_PX := 12
const LABEL_PAD_PX := 4.0
const MIN_LABEL_BAND_PX := 40.0
## The legend above the plot: names, swatch length and the room each entry takes, pixels.
const LEGEND_NAMES := ["Left edge", "Centre", "Right edge"]
const LEGEND_SWATCH_PX := 18.0
const LEGEND_WIDTH_PX := 96.0
## Formats for axis labels.
const HEIGHT_FORMAT := "%.1f m"
const DISTANCE_FORMAT := "%d m"
## Separates an element's number from its kind in a band label, such as "20 Corner".
const LABEL_SEPARATOR := " "


## Draws the whole view. `data` holds `section` (PackedVector4Array of distance,
## left, centre, right), `spans`, `points`, `labels` (one per element), `start_s`
## (negative for none), `selected_element` and `selected_point`.
static func draw(canvas: CanvasItem, scale: SideScale, data: Dictionary) -> void:
	var font: Font = canvas.get_theme_default_font()
	canvas.draw_rect(scale.plot_rect(), COLOUR_PLOT)
	_draw_grid(canvas, scale, font)
	_draw_bands(canvas, scale, font, data)
	_draw_road(canvas, scale, data["section"])
	_draw_start(canvas, scale, font, data["start_s"])
	_draw_points(canvas, scale, data["points"], data["selected_point"])
	_draw_legend(canvas, scale, font)


## Horizontal lines at nice height steps, labelled on the left; vertical lines at nice
## distance steps, labelled along the bottom.
static func _draw_grid(canvas: CanvasItem, scale: SideScale, font: Font) -> void:
	var plot := scale.plot_rect()
	var h_step := SideScale.nice_step(scale.px_per_m_height())
	for h in SideScale.grid_values(scale.low_m, scale.high_m, h_step):
		var y := scale.to_pixel(0.0, h).y
		canvas.draw_line(Vector2(plot.position.x, y), Vector2(plot.end.x, y), COLOUR_GRID, GRID_PX)
		var at := Vector2(LABEL_PAD_PX, y + FONT_PX / 2.0)
		canvas.draw_string(font, at, HEIGHT_FORMAT % h, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX, COLOUR_LABEL)
	var span := scale.visible_range()
	var s_step := SideScale.nice_step(1.0 / scale.m_per_px)
	var label_y := plot.end.y + SideKnobs.BAND_GAP_PX + SideKnobs.BAND_PX + FONT_PX + LABEL_PAD_PX
	for s in SideScale.grid_values(span.x, span.y, s_step):
		var x := scale.to_pixel(s, 0.0).x
		canvas.draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), COLOUR_GRID, GRID_PX)
		var text := DISTANCE_FORMAT % roundi(s)
		# Leave out a label that would run off the right edge of the view (T-198).
		if x + LABEL_PAD_PX + font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX).x > scale.size.x:
			continue
		canvas.draw_string(font, Vector2(x + LABEL_PAD_PX, label_y), text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX, COLOUR_LABEL)


## The element band: one block per element, alternating, the selected one in the accent
## colour, each labelled with its number and kind when wide enough.
static func _draw_bands(canvas: CanvasItem, scale: SideScale, font: Font, data: Dictionary) -> void:
	var labels: PackedStringArray = data["labels"]
	for span: Vector3 in data["spans"]:
		var index := int(span.x)
		var rect := SideKnobs.band_rect(span.y, span.z, scale)
		if rect.size.x <= 0.0:
			continue
		var colour := COLOUR_BAND_A if index % 2 == 0 else COLOUR_BAND_B
		canvas.draw_rect(rect, COLOUR_BAND_SELECTED if index == data["selected_element"] else colour)
		if rect.size.x >= MIN_LABEL_BAND_PX and index < labels.size():
			var at := rect.position + Vector2(LABEL_PAD_PX, rect.size.y - LABEL_PAD_PX)
			var text := fit_label(font, labels[index], rect.size.x - LABEL_PAD_PX * 2.0)
			canvas.draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX, COLOUR_CENTRE)


## `label` if it fits in `max_px` pixels; else just its leading number (the part before
## the first separator); else nothing. A label is never cut mid-word (T-198).
static func fit_label(font: Font, label: String, max_px: float) -> String:
	# Try the whole label, then its number alone.
	var candidates := [label, label.get_slice(LABEL_SEPARATOR, 0)]
	for text: String in candidates:
		if font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX).x <= max_px:
			return text
	return ""


## The fill under the centre line, then the right edge, left edge and centre lines.
static func _draw_road(canvas: CanvasItem, scale: SideScale, section: PackedVector4Array) -> void:
	if section.size() < 2:
		return
	var lines := [PackedVector2Array(), PackedVector2Array(), PackedVector2Array()]
	for p in section:
		lines[0].append(scale.to_pixel(p.x, p.y))
		lines[1].append(scale.to_pixel(p.x, p.z))
		lines[2].append(scale.to_pixel(p.x, p.w))
	var bottom := scale.plot_rect().end.y
	var fill: PackedVector2Array = lines[1].duplicate()
	fill.append(Vector2(lines[1][lines[1].size() - 1].x, bottom))
	fill.append(Vector2(lines[1][0].x, bottom))
	canvas.draw_colored_polygon(fill, COLOUR_FILL)
	canvas.draw_polyline(lines[2], COLOUR_RIGHT, ROAD_PX, true)
	canvas.draw_polyline(lines[0], COLOUR_LEFT, ROAD_PX, true)
	canvas.draw_polyline(lines[1], COLOUR_CENTRE, ROAD_PX, true)


## A vertical line at the start, labelled at the top, when the track has one.
static func _draw_start(canvas: CanvasItem, scale: SideScale, font: Font, start_s: float) -> void:
	if start_s < 0.0:
		return
	var plot := scale.plot_rect()
	var x := scale.to_pixel(start_s, 0.0).x
	if x < plot.position.x or x > plot.end.x:
		return
	canvas.draw_dashed_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), COLOUR_START, ROAD_PX)
	canvas.draw_string(font, Vector2(x + LABEL_PAD_PX, plot.position.y + FONT_PX), START_TEXT, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX, COLOUR_START)


## Each point: a guide from its slide arrow up to its knobs, the arrow and the knobs.
static func _draw_points(canvas: CanvasItem, scale: SideScale, points: Array, selected: String) -> void:
	var plot := scale.plot_rect()
	for h: Dictionary in SideKnobs.handles(points, scale):
		var at: Vector2 = h["at"]
		if at.x < plot.position.x - SideKnobs.PICK_PX or at.x > plot.end.x + SideKnobs.PICK_PX:
			continue
		var colour := COLOUR_KNOB_SELECTED if h["id"] == selected else COLOUR_KNOB
		if h["part"] == SideKnobs.PART_SLIDE:
			canvas.draw_dashed_line(Vector2(at.x, plot.end.y), Vector2(at.x, plot.position.y), colour, GUIDE_PX)
			canvas.draw_colored_polygon(arrow(at), colour)
			continue
		canvas.draw_circle(at, SideKnobs.KNOB_RADIUS_PX + OUTLINE_PX, COLOUR_OUTLINE)
		canvas.draw_circle(at, SideKnobs.KNOB_RADIUS_PX, _edge_colour(h["part"], colour))


## The slide arrow centred on `at`: a double-headed diamond pointing along the lap.
static func arrow(at: Vector2) -> PackedVector2Array:
	var r := SideKnobs.ARROW_PX
	return PackedVector2Array([at + Vector2(-r, 0), at + Vector2(0, -r / 2.0), at + Vector2(r, 0), at + Vector2(0, r / 2.0)])


## A split point's edge knobs take their edge's line colour; the rest take `colour`.
static func _edge_colour(part: String, colour: Color) -> Color:
	if part == SideKnobs.PART_LEFT:
		return COLOUR_LEFT
	if part == SideKnobs.PART_RIGHT:
		return COLOUR_RIGHT
	return colour


## Names the three road lines in a row above the plot, ending at its right edge.
static func _draw_legend(canvas: CanvasItem, scale: SideScale, font: Font) -> void:
	var plot := scale.plot_rect()
	var colours := [COLOUR_LEFT, COLOUR_CENTRE, COLOUR_RIGHT]
	var y := plot.position.y - SideScale.MARGIN_TOP_PX / 2.0
	var x := plot.end.x - LEGEND_WIDTH_PX * LEGEND_NAMES.size()
	for k in LEGEND_NAMES.size():
		canvas.draw_line(Vector2(x, y), Vector2(x + LEGEND_SWATCH_PX, y), colours[k], ROAD_PX)
		var at := Vector2(x + LEGEND_SWATCH_PX + LABEL_PAD_PX, y + FONT_PX / 2.0 - 1.0)
		canvas.draw_string(font, at, LEGEND_NAMES[k], HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX, COLOUR_LABEL)
		x += LEGEND_WIDTH_PX
