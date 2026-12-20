## Upgrades an older .stbg manifest to the format version this runtime reads, one minor
## version at a time (STBG-NFR-3: a track written by any older minor version of this major
## version keeps loading). The loader only ever sees the current shape.
## Loader layer: engine-free data handling only.
extends RefCounted

const Semver := preload("res://addons/stbg_runtime/loader/semver.gd")

## Index of the minor version in a parsed `[major, minor, patch]`.
const MINOR := 1


## Returns `manifest` upgraded to `target` (a version text such as "0.3.0"), or `manifest`
## unchanged when it is already there. The caller has checked that the major version matches
## and the minor version is not newer; the original dictionary is never modified.
static func to_version(manifest: Dictionary, target: String) -> Dictionary:
	var goal := Semver.parse(target)
	var current := Semver.parse(str(manifest.get("format_version", "")))
	if goal.is_empty() or current.is_empty():
		return manifest
	# Apply the step for each minor version in turn, so 0.1 passes through every later step.
	var upgraded := manifest.duplicate(true)
	for minor in range(current[MINOR], goal[MINOR]):
		upgraded = _step_from(minor, upgraded)
		upgraded["format_version"] = "%d.%d.0" % [goal[0], minor + 1]
	return upgraded


## Applies the migration that leaves minor version `minor` of this major version.
static func _step_from(minor: int, manifest: Dictionary) -> Dictionary:
	match minor:
		1:
			return _from_0_1(manifest)
		2:
			return _from_0_2(manifest)
		_:
			return manifest


## 0.1 to 0.2 adds only the optional `road_surface` (STBG-18); a package without one keeps
## meaning "no road surface grid", so nothing in the manifest changes but its version.
static func _from_0_1(manifest: Dictionary) -> Dictionary:
	return manifest


## 0.2 to 0.3 adds only the optional `lighting.post`, `lighting.post.water` and
## `lighting.ground` blocks (the environment look); a package without them keeps meaning
## "the look before the blocks existed", so nothing in the manifest changes but its version.
static func _from_0_2(manifest: Dictionary) -> Dictionary:
	return manifest
