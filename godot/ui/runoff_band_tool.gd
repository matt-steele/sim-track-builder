## The verge band tool of the drivable areas card (T-021, SURF-2): it waits for two map
## clicks beside the road, where a band of one surface starts and where it ends, and
## then asks the session to add it at the chosen width. The side is the one the first
## click is on. The tool only remembers the clicks; the panel owns the selection.
extends RefCounted

## The surface (save name) and width, metres, of the band being placed.
var surface := ""
var width_m := 0.0
## Whether the first click has been made, and where it was (map metres).
var has_start := false
var start := Vector2.ZERO


## Starts placing a band of `band_surface`, `band_width_m` wide, forgetting any earlier click.
func begin(band_surface: String, band_width_m: float) -> void:
	surface = band_surface
	width_m = band_width_m
	has_start = false


## Whether a band is being placed.
func active() -> bool:
	return surface != ""


## Forgets the band being placed.
func cancel() -> void:
	surface = ""
	has_start = false


## A map click at `at`: the first is remembered as the band's start and returns
## `{id: "", error: ""}`; the second adds the band and returns the session's
## `{id, error}`. Either way a finished or failed band stops the tool.
func click(session: TrackSession, at: Vector2) -> Dictionary:
	if not has_start:
		has_start = true
		start = at
		return {"id": "", "error": ""}
	var result: Dictionary = session.add_runoff_band_at(surface, width_m, start, at)
	cancel()
	return result
