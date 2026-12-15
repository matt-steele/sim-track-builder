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
	return "%s %s" % [String.num(shown, decimals), label(unit, system).strip_edges()]
