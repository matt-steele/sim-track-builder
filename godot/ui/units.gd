## Display units (PREF: metric or imperial). Tracks are always stored and edited in
## metres; only what the user reads and types is converted. Every conversion goes
## through here, so a panel never multiplies by a magic number itself.
extends RefCounted

## The unit systems a user can pick, in Preferences order.
enum System { METRIC, IMPERIAL }

## Save names of the systems, in System order (stored in preferences.cfg).
const SYSTEM_NAMES := ["metric", "imperial"]
## Labels of the systems, in System order.
const SYSTEM_LABELS := ["Metric (m, km/h)", "Imperial (ft, mph)"]
## Feet in one metre (exact by definition: 1 ft = 0.3048 m).
const FEET_PER_METRE := 1.0 / 0.3048
## Miles per hour in one kilometre per hour (1 mi = 1.609344 km).
const MPH_PER_KMH := 1.0 / 1.609344
## Miles in one kilometre.
const MILES_PER_KM := 1.0 / 1.609344
## Metric unit suffix -> [imperial suffix, imperial units per metric unit].
## Units not listed (degrees, %, counts) are the same in both systems.
const CONVERSIONS := {
	"m": ["ft", FEET_PER_METRE],
	"km": ["mi", MILES_PER_KM],
	"km/h": ["mph", MPH_PER_KMH],
	"cm": ["in", FEET_PER_METRE * 12.0 / 100.0],
}


## A number followed by a metric unit, in text written elsewhere (the core's summaries
## and messages): the number, then the unit. Longest units first so "km/h" wins over "km".
const METRIC_IN_TEXT := "(-?\\d+(?:\\.\\d+)?) ?(km/h|km|cm|m)\\b"

## The units the editor shows now. Set from preferences at start and when the user
## changes them; everything that shows a length reads it at refresh.
static var current: System = System.METRIC
static var _pattern: RegEx


## The system saved under `name`, or metric when the name is unknown.
static func system_from_name(name: String) -> System:
	var at := SYSTEM_NAMES.find(name)
	return System.METRIC if at < 0 else at as System


## The save name of `system`.
static func system_name(system: System) -> String:
	return SYSTEM_NAMES[system]


## Whether `unit` (a metric suffix such as "m") changes in `system`.
static func converts(unit: String, system: System) -> bool:
	return system == System.IMPERIAL and CONVERSIONS.has(unit.strip_edges())


## The suffix to show for metric `unit` in `system` ("m" -> "ft" in imperial).
static func label(unit: String, system: System) -> String:
	if not converts(unit, system):
		return unit
	# Keep any leading space the caller used (" m" -> " ft").
	return unit.replace(unit.strip_edges(), CONVERSIONS[unit.strip_edges()][0])


## Display units per metric unit for `unit` in `system` (1 when nothing changes).
static func factor(unit: String, system: System) -> float:
	return CONVERSIONS[unit.strip_edges()][1] if converts(unit, system) else 1.0


## A metric value as shown in `system`.
static func to_display(value: float, unit: String, system: System) -> float:
	return value * factor(unit, system)


## A shown value back in metric, for storing.
static func from_display(value: float, unit: String, system: System) -> float:
	return value / factor(unit, system)


## A metric value as text in `system`, such as "16.4 ft", with `decimals` places.
static func text(value: float, unit: String, system: System, decimals := 1) -> String:
	var shown := to_display(value, unit, system)
	# A fixed number of decimals, as the metric texts were written ("1.50 m").
	var number := ("%." + str(decimals) + "f") % shown
	return "%s %s" % [number, label(unit, system).strip_edges()]


## A metric value as text in the current units, such as "16.4 ft".
static func length(value: float, decimals := 1, unit := "m") -> String:
	return text(value, unit, current, decimals)


## A step for a number box showing `unit` in `system`: the metric step converted, then
## rounded down to a power of ten so the box counts in tidy numbers (0.05 m -> 0.1 ft).
static func nice_step(step: float, unit: String, system: System) -> float:
	if not converts(unit, system) or step <= 0.0:
		return step
	return pow(10.0, floorf(log(step * factor(unit, system)) / log(10.0)))


## `metric_text` with every "<number> <metric unit>" rewritten in the current units,
## keeping the number of decimals it had. For text the core writes (element summaries,
## messages), which is always metric.
static func convert_text(metric_text: String) -> String:
	if current == System.METRIC:
		return metric_text
	if _pattern == null:
		_pattern = RegEx.create_from_string(METRIC_IN_TEXT)
	var result := ""
	var at := 0
	for found in _pattern.search_all(metric_text):
		var number := found.get_string(1)
		var decimals := number.length() - number.find(".") - 1 if number.contains(".") else 0
		result += metric_text.substr(at, found.get_start() - at) + text(number.to_float(), found.get_string(2), current, decimals)
		at = found.get_end()
	return result + metric_text.substr(at)
