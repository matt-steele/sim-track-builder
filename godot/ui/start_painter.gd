## Geometry and drawing for the start/finish on the map (T-073): the black-and-white
## checkered start line, each grid slot's markings drawn like a real grid box (a white
## front bar across the slot with legs running back, and yellow position lines carrying
## the bar on to either side), the pit boxes beside the road as outlined bays (T-023),
## the badge that counts the grid spots, and a point-to-point track's separate checkered
## finish line with its own badge (T-071). The geometry functions
## work in map metres and return new arrays, so they can be tested without drawing;
## the draw functions convert through the camera and draw on the canvas they are given.
extends RefCounted

## Colours of the checkers, the slot markings and the badge.
const CHECKER_DARK := Color(0.05, 0.05, 0.05)
const CHECKER_LIGHT := Color(1, 1, 1)
const SLOT_WHITE := Color(1, 1, 1)
const SLOT_YELLOW := Color(1.0, 0.82, 0.1)
const BADGE_BACK := Color(0.08, 0.09, 0.1, 0.85)
const BADGE_TEXT := Color(1, 1, 1)
const BADGE_WARN := Color(1.0, 0.75, 0.3)
const PIT_BOX := Color(0.45, 0.8, 1.0)
## Side of one checker square, metres, and the rows of squares across the road.
const CHECKER_M := 1.0
const CHECKER_ROWS := 2
## Below this many pixels per square the checkers would be noise, so a plain line is drawn.
const MIN_CHECKER_PX := 2.0
## Width of the plain line drawn instead of tiny checkers, pixels.
const PLAIN_LINE_PX := 3.0
## The furthest the yellow position lines reach past each end of a grid box's front bar,
## metres. The box's own size comes from the track (a start view's `slot_size` and
## `box_size`, as `Vector2(length, width)`), so it is saved and edited on the Grid card.
const POSITION_LINE_M := 1.5
## Sizes used when a start view carries none (a view from before the sizes were saved):
## a grid box about a car's width with legs 3 m back, and a pit bay 6 m by 3 m.
const FALLBACK_SLOT_SIZE := Vector2(3.0, 2.0)
const FALLBACK_BOX_SIZE := Vector2(6.0, 3.0)
## Width of the slot markings, pixels, never thinner than the minimum.
const SLOT_LINE_M := 0.2
const MIN_SLOT_LINE_PX := 1.0
## The badge: font size, padding round the text and its gap from the line's left end, pixels.
const BADGE_FONT_PX := 13
const BADGE_PAD_PX := 4.0
const BADGE_GAP_PX := 14.0
## The badge's wording.
const COUNT_FORMAT := "%d grid · %d pits"
const SHORT_FORMAT := "  (%d need %d m)"
const FINISH_TEXT := "Finish"


## The checker squares across the line from `left` to `right`, each a 4-point polygon in
## map metres, with `forward` the unit direction of travel. Squares alternate colour along
## and across the line; `dark_first(i)` tells the colour of square `i`. Rows run back
## from the line, so the line itself is the squares' front edge.
static func checker_squares(left: Vector2, right: Vector2, forward: Vector2) -> Array[PackedVector2Array]:
	var squares: Array[PackedVector2Array] = []
	var across := right - left
	var count := maxi(1, ceili(across.length() / CHECKER_M))
	var step := across / count
	var back := -forward.normalized() * CHECKER_M
	for row in CHECKER_ROWS:
		for i in count:
			var a := left + step * i + back * row
			squares.append(PackedVector2Array([a, a + step, a + step + back, a + back]))
	return squares


## Whether square `index` of `checker_squares` (for a line `count` squares across) is dark.
static func is_dark(index: int, count: int) -> bool:
	return (index % count + index / count) % 2 == 0


## Squares across a line from `left` to `right`, as `checker_squares` lays them out.
static func squares_across(left: Vector2, right: Vector2) -> int:
	return maxi(1, ceili((right - left).length() / CHECKER_M))


## The markings of one grid slot whose front centre is `at`, facing unit `forward`, in map
## metres: `bar` (the front bar's two ends), `legs` (two segments running back from its
## ends) and `position` (the yellow lines that carry the bar's line on past each end, as
## on a real grid). `size` is the slot's `Vector2(length, width)`: the legs run `length`
## back and the bar is `width` across. `lateral` is the slot's signed distance left of the road's middle and
## `half_road` the road's half width; the yellow lines stop at the road edge outside and
## at the middle inside, so slots near the edge of a narrow road still draw on the road.
static func slot_mark(at: Vector2, forward: Vector2, lateral: float, half_road: float, size: Vector2) -> Dictionary:
	var ahead := forward.normalized()
	# The left of travel on a y-south map is the forward vector turned a quarter anticlockwise on screen.
	var outward := Vector2(ahead.y, -ahead.x) * (1.0 if lateral >= 0.0 else -1.0)
	var half_slot := size.y / 2.0
	var back := -ahead * size.x
	var outer := at + outward * half_slot
	var inner := at - outward * half_slot
	var room_out := clampf(half_road - absf(lateral) - half_slot, 0.0, POSITION_LINE_M)
	var room_in := clampf(absf(lateral) - half_slot, 0.0, POSITION_LINE_M)
	return {
		"bar": PackedVector2Array([inner, outer]),
		"legs": [PackedVector2Array([inner, inner + back]), PackedVector2Array([outer, outer + back])],
		"position": [
			PackedVector2Array([outer, outer + outward * room_out]),
			PackedVector2Array([inner, inner - outward * room_in]),
		],
	}


## The outline of a pit box bay centred on `at`, facing unit `forward`, in map metres:
## a closed rectangle (five points, the first repeated last) `size.y` across and `size.x`
## along the direction of travel, with `size` the bay's `Vector2(length, width)`.
static func box_outline(at: Vector2, forward: Vector2, size: Vector2) -> PackedVector2Array:
	var along := forward.normalized() * (size.x / 2.0)
	var across := Vector2(along.y, -along.x).normalized() * (size.y / 2.0)
	var corners := [at + along + across, at + along - across, at - along - across, at - along + across]
	return PackedVector2Array(corners + [corners[0]])


## How far `at` is left of the middle of the line from `left` to `right` (negative when
## right of it), metres, with `forward` the direction of travel.
static func lateral_of(at: Vector2, left: Vector2, right: Vector2, forward: Vector2) -> float:
	var ahead := forward.normalized()
	return (at - (left + right) / 2.0).dot(Vector2(ahead.y, -ahead.x))


## The badge text for a start view: the counts, and what the full grid needs when fewer fit.
static func count_text(start: Dictionary) -> String:
	var text := COUNT_FORMAT % [start["grid_slots"], start["pit_boxes"]]
	if start["grid_slots"] < start["full_slots"]:
		text += SHORT_FORMAT % [start["full_slots"], ceili(start["full_grid_m"])]
	return text


## A point-to-point track's finish line in a start view, as `{left, right, forward}`, or
## an empty dictionary on a circuit, where the start line is also the finish.
static func finish_line(start: Dictionary) -> Dictionary:
	if not start.has("finish_left"):
		return {}
	return {"left": start["finish_left"], "right": start["finish_right"], "forward": start["finish_forward"]}


## Draws the start/finish described by `start` (TrackSession.start_view()): the pit
## boxes beside the road, the slots, the checkered line, the count badge, and the
## separate finish line of a point-to-point track.
static func draw_start(canvas: CanvasItem, camera: RefCounted, start: Dictionary, antialias: bool) -> void:
	var left: Vector2 = start["left"]
	var right: Vector2 = start["right"]
	var forward: Vector2 = start["forward"]
	var line_px := maxf(MIN_SLOT_LINE_PX, SLOT_LINE_M * camera.scale)
	var half_road := left.distance_to(right) / 2.0
	var slot_size: Vector2 = start.get("slot_size", FALLBACK_SLOT_SIZE)
	var box_size: Vector2 = start.get("box_size", FALLBACK_BOX_SIZE)
	for bay: Dictionary in start.get("boxes", []):
		canvas.draw_polyline(_pixels(box_outline(bay["at"], bay["forward"], box_size), camera), PIT_BOX, line_px, antialias)
	for slot: Dictionary in start["slots"]:
		var lateral := lateral_of(slot["at"], left, right, forward)
		_draw_slot(canvas, camera, slot_mark(slot["at"], slot["forward"], lateral, half_road, slot_size), line_px, antialias)
	_draw_checkers(canvas, camera, left, right, forward)
	_draw_badge(canvas, camera.to_view(left), count_text(start), start["grid_slots"] < start["full_slots"])
	var finish := finish_line(start)
	if not finish.is_empty():
		_draw_checkers(canvas, camera, finish["left"], finish["right"], finish["forward"])
		_draw_badge(canvas, camera.to_view(finish["left"]), FINISH_TEXT, false)


## Draws one slot's markings, already laid out by `slot_mark`.
static func _draw_slot(canvas: CanvasItem, camera: RefCounted, mark: Dictionary, line_px: float, antialias: bool) -> void:
	canvas.draw_polyline(_pixels(mark["bar"], camera), SLOT_WHITE, line_px, antialias)
	for leg: PackedVector2Array in mark["legs"]:
		canvas.draw_polyline(_pixels(leg, camera), SLOT_WHITE, line_px, antialias)
	for line: PackedVector2Array in mark["position"]:
		if line[0] != line[1]:
			canvas.draw_polyline(_pixels(line, camera), SLOT_YELLOW, line_px, antialias)


## Draws the checkered line, or a plain white line when the squares would be too small to see.
static func _draw_checkers(canvas: CanvasItem, camera: RefCounted, left: Vector2, right: Vector2, forward: Vector2) -> void:
	if CHECKER_M * camera.scale < MIN_CHECKER_PX:
		canvas.draw_line(camera.to_view(left), camera.to_view(right), CHECKER_LIGHT, PLAIN_LINE_PX)
		return
	var count := squares_across(left, right)
	var squares := checker_squares(left, right, forward)
	for i in squares.size():
		canvas.draw_colored_polygon(_pixels(squares[i], camera), CHECKER_DARK if is_dark(i, count) else CHECKER_LIGHT)


## Draws the count badge beside pixel `anchor`; the text is amber when the grid is short.
static func _draw_badge(canvas: CanvasItem, anchor: Vector2, text: String, short: bool) -> void:
	var font := ThemeDB.fallback_font
	var text_size := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, BADGE_FONT_PX)
	var corner := anchor + Vector2(BADGE_GAP_PX, -BADGE_GAP_PX - text_size.y)
	canvas.draw_rect(Rect2(corner, text_size).grow(BADGE_PAD_PX), BADGE_BACK)
	var baseline := corner + Vector2(0.0, font.get_ascent(BADGE_FONT_PX))
	canvas.draw_string(font, baseline, text, HORIZONTAL_ALIGNMENT_LEFT, -1, BADGE_FONT_PX, BADGE_WARN if short else BADGE_TEXT)


## Map points as view pixels, in a new array.
static func _pixels(points: PackedVector2Array, camera: RefCounted) -> PackedVector2Array:
	var out := PackedVector2Array()
	out.resize(points.size())
	for i in points.size():
		out[i] = camera.to_view(points[i])
	return out
