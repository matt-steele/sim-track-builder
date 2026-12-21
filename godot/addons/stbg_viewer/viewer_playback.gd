## Playback state for the viewer's driver's-eye camera (play, pause, speed, scrub) and the text
## formats its controls show. Engine-free: plain numbers, no scene types, so it is unit tested
## without a window.
extends RefCounted

## Speeds the driver's-eye camera travels at, in metres per second; the first is the default.
const BASE_SPEED_MS := 40.0
## Playback speed multipliers on `BASE_SPEED_MS`, in the order the selector lists them.
const SPEED_FACTORS: Array[float] = [1.0, 0.25, 0.5, 2.0, 4.0]
## Index in `SPEED_FACTORS` used when nothing was chosen.
const DEFAULT_SPEED_INDEX := 0
## Hours in a day and minutes in an hour, for the clock text.
const HOURS_PER_DAY := 24.0
const MINUTES_PER_HOUR := 60

## Length of the line in metres (0 when the package has none).
var length_m := 0.0
## Distance travelled along the line, in metres.
var distance_m := 0.0
## True while the camera advances by itself.
var playing := false
## Index into `SPEED_FACTORS`.
var speed_index := DEFAULT_SPEED_INDEX


## The speed in metres per second for `index`; out-of-range indices give the default speed.
static func speed_ms(index: int) -> float:
	if index < 0 or index >= SPEED_FACTORS.size():
		index = DEFAULT_SPEED_INDEX
	return BASE_SPEED_MS * SPEED_FACTORS[index]


## The label of speed `index`, for example "2x".
static func speed_label(index: int) -> String:
	return "%sx" % String.num(SPEED_FACTORS[index]).trim_suffix(".0")


## A clock reading such as "07:30" for `hour` (hours from midnight, wrapped into one day).
static func format_hour(hour: float) -> String:
	# Round to whole minutes first so 7.999 reads 08:00 and never 07:60.
	var total := roundi(fposmod(hour, HOURS_PER_DAY) * MINUTES_PER_HOUR) % int(HOURS_PER_DAY * MINUTES_PER_HOUR)
	return "%02d:%02d" % [total / MINUTES_PER_HOUR, total % MINUTES_PER_HOUR]


## Starts a new line of `length` metres at its start, paused.
func reset(length: float) -> void:
	length_m = maxf(length, 0.0)
	distance_m = 0.0
	playing = false


## True when there is a line to travel along.
func has_line() -> bool:
	return length_m > 0.0


## Moves along the line for `delta` seconds when playing, wrapping round a lap.
func advance(delta: float) -> void:
	if not playing or not has_line():
		return
	distance_m = fposmod(distance_m + delta * speed_ms(speed_index), length_m)


## Flips between playing and paused; returns the new state. Nothing plays without a line.
func toggle() -> bool:
	playing = not playing and has_line()
	return playing


## Position along the line as a share from 0 to 1.
func fraction() -> float:
	return distance_m / length_m if has_line() else 0.0


## Jumps to `share` (0 to 1, clamped) of the line.
func seek(share: float) -> void:
	distance_m = clampf(share, 0.0, 1.0) * length_m


## Sets the speed index, ignoring one outside `SPEED_FACTORS`.
func set_speed_index(index: int) -> void:
	if index >= 0 and index < SPEED_FACTORS.size():
		speed_index = index


## The progress text, for example "420 / 3200 m".
func describe() -> String:
	return "%d / %d m" % [roundi(distance_m), roundi(length_m)]
