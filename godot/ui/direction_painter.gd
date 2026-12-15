## Direction arrows painted on the road (Matt's direction request): chevrons pointing
## the way the track is driven, spaced along the centreline, which runs in driving
## order. The geometry functions work in map metres and return new arrays, so they can
## be tested without drawing; `draw_arrows` converts through the camera and draws.
extends RefCounted

## Colour of the arrows: paint on the road, light enough to sit under the racing line.
const ARROW := Color(1, 1, 1, 0.5)
## Distance between arrows along the road, metres, and the closest they may be on screen, pixels.
const ARROW_SPACING_M := 40.0
const ARROW_MIN_GAP_PX := 90.0
## An arrow's length along the road and its half width across it, metres, and the
## smallest it is drawn, pixels, so it still reads when zoomed out.
const ARROW_LENGTH_M := 3.0
const ARROW_HALF_WIDTH_M := 2.0
const ARROW_MIN_PX := 7.0
## Width of an arrow's strokes, pixels.
const ARROW_LINE_PX := 2.0


## Metres between arrows at `scale` pixels per metre: the set spacing, or wider when
## zoomed out so they never crowd closer than `ARROW_MIN_GAP_PX`.
static func spacing_for(scale: float) -> float:
	return maxf(ARROW_SPACING_M, ARROW_MIN_GAP_PX / scale)


## Where the arrows go along `points` (map metres, in driving order), every `spacing`
## metres starting half a spacing in: each `{at, forward}`, `forward` a unit vector.
static func arrow_marks(points: PackedVector2Array, spacing: float) -> Array[Dictionary]:
	var marks: Array[Dictionary] = []
	if points.size() < 2 or spacing <= 0.0:
		return marks
	var next := spacing / 2.0
	var walked := 0.0
	for i in points.size() - 1:
		var segment := points[i + 1] - points[i]
		var length := segment.length()
		if length <= 0.0:
			continue
		# Every mark that falls inside this segment, at its exact distance along it.
		while next <= walked + length:
			marks.append({"at": points[i] + segment * ((next - walked) / length), "forward": segment / length})
			next += spacing
		walked += length
	return marks


## A chevron at `at` pointing along unit `forward`: its two tail ends and its tip
## between them, `length` long and `half_width` either side, in the units given.
static func chevron(at: Vector2, forward: Vector2, length: float, half_width: float) -> PackedVector2Array:
	# Left of travel on a y-south map: the forward vector turned a quarter anticlockwise on screen.
	var left := Vector2(forward.y, -forward.x)
	var tail := at - forward * (length / 2.0)
	return PackedVector2Array([tail + left * half_width, at + forward * (length / 2.0), tail - left * half_width])


## Draws the arrows along `centre` (map metres) through `camera`.
static func draw_arrows(canvas: CanvasItem, camera: RefCounted, centre: PackedVector2Array, antialias: bool) -> void:
	var grow := maxf(1.0, ARROW_MIN_PX / (ARROW_LENGTH_M * camera.scale))
	for mark: Dictionary in arrow_marks(centre, spacing_for(camera.scale)):
		var shape := chevron(mark["at"], mark["forward"], ARROW_LENGTH_M * grow, ARROW_HALF_WIDTH_M * grow)
		for i in shape.size():
			shape[i] = camera.to_view(shape[i])
		canvas.draw_polyline(shape, ARROW, ARROW_LINE_PX, antialias)
