## Pure placement rules for the floating cards (the tool card and the inspector):
## keeping a card inside the canvas, and turning a remembered position to and from
## the plain values the preferences file stores. No state, so every rule is testable.
extends RefCounted

## Gap kept between a card and the canvas edge, pixels.
const MARGIN := 12
## Pixels of a card's header that must stay on the canvas, so it can always be grabbed.
const GRAB_STRIP := 48
## Keys of a stored position.
const KEY_X := "x"
const KEY_Y := "y"


## `at` moved so a card of `card` size lies inside a `canvas`, less `MARGIN` on every
## side. A card larger than the canvas sits at the top-left margin.
static func clamp_to_canvas(at: Vector2, card: Vector2, canvas: Vector2) -> Vector2:
	var max_x := maxf(MARGIN, canvas.x - card.x - MARGIN)
	var max_y := maxf(MARGIN, canvas.y - card.y - MARGIN)
	return Vector2(clampf(at.x, MARGIN, max_x), clampf(at.y, MARGIN, max_y))


## Where a card of `card` size docks by default: the canvas's top-right, left of the
## `right` pixels the view column takes.
static func docked_right(card: Vector2, canvas: Vector2, right: float) -> Vector2:
	return Vector2(maxf(MARGIN, canvas.x - right - card.x - MARGIN), MARGIN)


## `at` as plain values for the preferences file.
static func encode(at: Vector2) -> Dictionary:
	return {KEY_X: at.x, KEY_Y: at.y}


## A position stored by `encode`, or Vector2.INF when `data` is missing or malformed.
static func decode(data: Variant) -> Vector2:
	if not (data is Dictionary and data.get(KEY_X) is float and data.get(KEY_Y) is float):
		return Vector2.INF
	return Vector2(data[KEY_X], data[KEY_Y])
