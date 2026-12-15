## The Elevation view's mapping between track metres and pixels (T-052): distance
## along the lap runs left to right and height runs up. Distance can be zoomed and
## panned; height fits the track's own range. Pure maths, no drawing.
extends RefCounted

## Pixels kept clear round the plot for the axis labels and the element band.
const MARGIN_LEFT_PX := 56.0
const MARGIN_RIGHT_PX := 16.0
const MARGIN_TOP_PX := 28.0
const MARGIN_BOTTOM_PX := 56.0
## The smallest height range drawn, metres, so a flat track is not magnified into hills.
const MIN_RANGE_M := 4.0
## The most and least metres of height the plot can span (vertical zoom limits).
const MIN_ZOOM_RANGE_M := 0.5
const MAX_ZOOM_RANGE_M := 4000.0
## Spare height above and below the track's range, as a fraction of the range.
const HEIGHT_SPARE := 0.15
## The most and least metres of lap one pixel can show (zoom limits).
const MAX_ZOOM_IN_M_PER_PX := 0.02
const MIN_VISIBLE_M := 10.0
## Labelled grid steps are 1, 2 or 5 times a power of ten, at least this many pixels apart.
const MIN_GRID_GAP_PX := 48.0
const NICE_STEPS := [1.0, 2.0, 5.0]

## The control's size, pixels.
var size := Vector2(800, 400)
## Lap length, metres (the most that can be shown at once).
var length_m := 1.0
## Distance at the plot's left edge, metres, and metres per pixel along.
var start_m := 0.0
var m_per_px := 1.0
## Height at the plot's bottom and top, metres.
var low_m := -MIN_RANGE_M / 2.0
var high_m := MIN_RANGE_M / 2.0


## The plot rectangle inside the margins, pixels.
func plot_rect() -> Rect2:
	var top_left := Vector2(MARGIN_LEFT_PX, MARGIN_TOP_PX)
	var inner := size - top_left - Vector2(MARGIN_RIGHT_PX, MARGIN_BOTTOM_PX)
	return Rect2(top_left, inner.max(Vector2.ONE))


## The strip left of the plot where the height labels are; dragging up or down in it
## zooms the height axis (T-108).
func height_axis_rect() -> Rect2:
	var plot := plot_rect()
	return Rect2(0.0, plot.position.y, plot.position.x, plot.size.y)


## Shows the whole lap of `length` metres across the plot.
func fit_length(length: float) -> void:
	length_m = maxf(length, MIN_VISIBLE_M)
	start_m = 0.0
	m_per_px = length_m / plot_rect().size.x


## Fits the height axis to `heights` (metres), keeping MIN_RANGE_M and some spare.
func fit_heights(heights: PackedFloat32Array) -> void:
	# Find the range, widen it to the minimum about its middle, then add the spare.
	var low := 0.0
	var high := 0.0
	if not heights.is_empty():
		low = Array(heights).min()
		high = Array(heights).max()
	var middle := (low + high) / 2.0
	var half := maxf(high - low, MIN_RANGE_M) / 2.0 * (1.0 + HEIGHT_SPARE * 2.0)
	low_m = middle - half
	high_m = middle + half


## Whether every height in `heights` (metres) is inside the plot's height range.
func contains_heights(heights: PackedFloat32Array) -> bool:
	for h in heights:
		if h < low_m or h > high_m:
			return false
	return true


## Sets the height range to `range_m` metres tall (clamped to the zoom limits) with
## height `anchor_h` at pixel row `y`, so a drag can zoom about where it began.
func zoom_heights_to(range_m: float, anchor_h: float, y: float) -> void:
	# The anchor keeps its share of the plot height, whatever the range.
	var plot := plot_rect()
	var range_clamped := clampf(range_m, MIN_ZOOM_RANGE_M, MAX_ZOOM_RANGE_M)
	var below := (plot.end.y - y) / plot.size.y
	low_m = anchor_h - below * range_clamped
	high_m = low_m + range_clamped


## The pixel for distance `s` and height `h`, metres.
func to_pixel(s: float, h: float) -> Vector2:
	var plot := plot_rect()
	var x := plot.position.x + (s - start_m) / m_per_px
	var y := plot.end.y - (h - low_m) / (high_m - low_m) * plot.size.y
	return Vector2(x, y)


## The distance under pixel column `x`, metres (not wrapped onto the lap).
func s_at(x: float) -> float:
	return start_m + (x - plot_rect().position.x) * m_per_px


## The height under pixel row `y`, metres.
func h_at(y: float) -> float:
	var plot := plot_rect()
	return low_m + (plot.end.y - y) / plot.size.y * (high_m - low_m)


## Zooms the distance axis by `factor` (above 1 zooms in) keeping pixel column `x` fixed.
func zoom_at(x: float, factor: float) -> void:
	# Keep the metre under the mouse where it is, then clamp the scale and the view.
	var anchor := s_at(x)
	var widest := length_m / plot_rect().size.x
	m_per_px = clampf(m_per_px / factor, MAX_ZOOM_IN_M_PER_PX, widest)
	start_m = anchor - (x - plot_rect().position.x) * m_per_px
	_clamp_start()


## Pans the distance axis by `pixels` (positive moves the track to the right).
func pan(pixels: float) -> void:
	start_m -= pixels * m_per_px
	_clamp_start()


## Keeps the view inside the lap.
func _clamp_start() -> void:
	var visible := plot_rect().size.x * m_per_px
	start_m = clampf(start_m, 0.0, maxf(length_m - visible, 0.0))


## The visible distance range `[from, to]`, metres.
func visible_range() -> Vector2:
	return Vector2(start_m, start_m + plot_rect().size.x * m_per_px)


## A grid step (1, 2 or 5 times a power of ten metres) that keeps lines at least
## MIN_GRID_GAP_PX apart when one metre is `px_per_m` pixels.
static func nice_step(px_per_m: float) -> float:
	var wanted := MIN_GRID_GAP_PX / maxf(px_per_m, 1e-9)
	var power := pow(10.0, floorf(log(wanted) / log(10.0)))
	for k: float in NICE_STEPS:
		if k * power >= wanted:
			return k * power
	return 10.0 * power


## Grid values from `from` to `to` (metres) at multiples of `step`.
static func grid_values(from: float, to: float, step: float) -> PackedFloat32Array:
	# Whole multiples of the step, so values never drift and zero is never -0.
	var values := PackedFloat32Array()
	var k := ceili(from / step - 1e-6)
	while k * step <= to + step * 1e-6:
		values.append(k * step)
		k += 1
	return values


## Pixels per metre of height.
func px_per_m_height() -> float:
	return plot_rect().size.y / (high_m - low_m)
