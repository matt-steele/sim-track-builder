## Reads a .stbg package's manifest and decides whether this runtime can load it
## (STBG-FR-15, STBG-NFR-3). It reads files and checks the version rules; it builds no scene.
## Loader layer: engine-free data handling only.
extends RefCounted

const Semver := preload("res://addons/stbg_runtime/loader/semver.gd")
const Migrations := preload("res://addons/stbg_runtime/loader/manifest_migrations.gd")

## Name of the manifest file at the top of every package.
const MANIFEST_FILE := "manifest.json"
## The `format` value every package carries.
const FORMAT_NAME := "stbg"
## Newest format version this runtime reads. Another major version, or a newer minor
## version, is refused; every older minor version of this major is read.
const SUPPORTED_FORMAT := "0.2.0"
## Version of this runtime add-on, compared with a package's `min_runtime_version`.
const RUNTIME_VERSION := "0.2.0"
## Top-level manifest keys the loader reads without a check of its own.
const REQUIRED_KEYS: Array[String] = [
	"format_version", "min_runtime_version", "track", "world", "chunks", "surfaces",
	"materials", "meshes", "lod_groups", "instances", "racing_line", "timing", "spawns",
	"cameras", "lighting",
]


## Reads `<folder>/manifest.json`. Returns `{"manifest": Dictionary, "errors": Array[String]}`;
## the manifest is empty when any error was found.
static func read(folder: String) -> Dictionary:
	# A missing or unreadable file is the first thing to report.
	var path := folder.path_join(MANIFEST_FILE)
	if not FileAccess.file_exists(path):
		return _failed(["%s not found" % path])
	var text := FileAccess.get_file_as_string(path)
	# JSON that does not parse, or is not an object, cannot be a manifest.
	var json := JSON.new()
	if json.parse(text) != OK or not json.data is Dictionary:
		return _failed(["%s is not a JSON object" % path])
	# Then the format and version rules decide whether this runtime may load it.
	var manifest: Dictionary = json.data
	var errors := check_compatibility(manifest)
	if not errors.is_empty():
		return _failed(errors)
	# An older minor version is upgraded here, so the rest of the runtime reads one shape.
	return {"manifest": Migrations.to_version(manifest, SUPPORTED_FORMAT), "errors": errors}


## Returns the reasons this runtime cannot load `manifest`; empty when it can.
static func check_compatibility(manifest: Dictionary) -> Array[String]:
	var errors: Array[String] = []
	if manifest.get("format", "") != FORMAT_NAME:
		errors.append('"format" must be "%s"' % FORMAT_NAME)
	# Every key the loader reads must be present.
	for key in REQUIRED_KEYS:
		if not manifest.has(key):
			errors.append('missing "%s"' % key)
	if not errors.is_empty():
		return errors
	return _check_versions(manifest)


## Checks `format_version` and `min_runtime_version` against what this runtime supports.
static func _check_versions(manifest: Dictionary) -> Array[String]:
	var errors: Array[String] = []
	var format := Semver.parse(str(manifest["format_version"]))
	var minimum := Semver.parse(str(manifest["min_runtime_version"]))
	if format.is_empty() or minimum.is_empty():
		errors.append("format_version and min_runtime_version must be major.minor.patch")
		return errors
	# Another major version, or a newer minor version of this major, is not understood.
	var supported := Semver.parse(SUPPORTED_FORMAT)
	if format[0] != supported[0]:
		errors.append("format version %s is a different major version than %s" % [manifest["format_version"], SUPPORTED_FORMAT])
	elif format[1] > supported[1]:
		errors.append("format version %s is newer than this runtime reads (%s)" % [manifest["format_version"], SUPPORTED_FORMAT])
	# The package may also demand a newer add-on than this one.
	if Semver.compare(minimum, Semver.parse(RUNTIME_VERSION)) > 0:
		errors.append("package needs runtime %s or newer (this is %s)" % [manifest["min_runtime_version"], RUNTIME_VERSION])
	return errors


## The result of a read that found `errors`.
static func _failed(errors: Array[String]) -> Dictionary:
	return {"manifest": {}, "errors": errors}
