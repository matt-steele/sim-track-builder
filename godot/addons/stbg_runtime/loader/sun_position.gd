## Where the sun is for a latitude and a time of day (STBG-FR-18). Engine-free maths: it
## returns degrees, and the features layer turns them into a light direction. The package
## carries no date, so the sun follows the equinox path (declination 0), which rises due
## east and sets due west. Loader layer.
extends RefCounted

## Degrees the sun turns around the Earth in one hour.
const DEGREES_PER_HOUR := 15.0
## Hour of solar noon.
const NOON_H := 12.0
## Hours in a day, used to wrap a start time.
const HOURS_PER_DAY := 24.0
## Full turn, for the afternoon azimuth.
const FULL_TURN_DEG := 360.0
## Below this the sun is at the zenith or nadir and has no azimuth.
const MIN_DENOMINATOR := 0.000001


## Returns `{"elevation_deg": float, "azimuth_deg": float}` for `hour` (hours from midnight,
## any value; it wraps) at `latitude_deg`. Azimuth is clockwise from north, 0 to 360.
static func at(hour: float, latitude_deg: float) -> Dictionary:
	var wrapped := fposmod(hour, HOURS_PER_DAY)
	var hour_angle := deg_to_rad((wrapped - NOON_H) * DEGREES_PER_HOUR)
	var latitude := deg_to_rad(latitude_deg)
	# With zero declination: sin(elevation) = cos(latitude) * cos(hour angle).
	var sin_elevation := cos(latitude) * cos(hour_angle)
	var elevation := asin(clampf(sin_elevation, -1.0, 1.0))
	# Azimuth from the angle at the pole: cos(az) = -sin(elevation) sin(lat) / (cos(el) cos(lat)).
	var denominator := cos(elevation) * cos(latitude)
	var azimuth := PI
	if absf(denominator) > MIN_DENOMINATOR:
		azimuth = acos(clampf(-sin_elevation * sin(latitude) / denominator, -1.0, 1.0))
	var azimuth_deg := rad_to_deg(azimuth)
	# Afternoon: the sun is west of south, so mirror the angle.
	if wrapped > NOON_H:
		azimuth_deg = FULL_TURN_DEG - azimuth_deg
	return {"elevation_deg": rad_to_deg(elevation), "azimuth_deg": azimuth_deg}
