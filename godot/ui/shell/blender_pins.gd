## Reads the pinned Blender release (`blender_plus/scripts/blender/pins.env`, the one place CI,
## the fetch script and the editor take the version and checksums from) and says which download
## suits this computer (TP-144). Pure functions over text, so tests need no files or network.
extends RefCounted

## The pins file, relative to the `blender_plus/` folder.
const PINS_FILE := "scripts/blender/pins.env"
## Pin keys.
const KEY_SERIES := "BLENDER_SERIES"
const KEY_VERSION := "BLENDER_VERSION"
const KEY_BASE_URL := "BLENDER_BASE_URL"
## Optional pin: extra base URLs (space separated), tried after the main one.
const KEY_MIRRORS := "BLENDER_MIRROR_URLS"
## How each operating system's download is named and unpacked. `suffix` ends the file name,
## `sha_key` is the pin holding its SHA-256, `kind` picks the unpack commands
## (blender_extractor.gd) and `binary` is the program inside the install folder (`%s` is the version).
const PLATFORMS := {
	"Windows": {
		"suffix": "windows-x64.zip", "sha_key": "BLENDER_WINDOWS_SHA256", "kind": "archive",
		"binary": "blender-%s-windows-x64/blender.exe", "arch": "x86_64",
	},
	"Linux": {
		"suffix": "linux-x64.tar.xz", "sha_key": "BLENDER_LINUX_SHA256", "kind": "archive",
		"binary": "blender-%s-linux-x64/blender", "arch": "x86_64",
	},
	"macOS": {
		"suffix": "macos-arm64.dmg", "sha_key": "BLENDER_MACOS_ARM64_SHA256", "kind": "dmg",
		"binary": "Blender.app/Contents/MacOS/Blender", "arch": "arm64",
	},
}
## Shown when Blender publishes no build for this computer.
const UNSUPPORTED_TEXT := "No Blender download is available for %s (%s). Install Blender 5.2 and set STB_BLENDER."
## Shown when the pins file is missing a value.
const BAD_PINS_TEXT := "The Blender pins file is incomplete (missing %s)."


## Parses `KEY=value` lines (comments start with `#`) into a dictionary.
static func parse(text: String) -> Dictionary:
	var pins := {}
	for line in text.split("\n", false):
		var clean := line.strip_edges()
		var equals := clean.find("=")
		if clean.begins_with("#") or equals <= 0:
			continue
		pins[clean.substr(0, equals).strip_edges()] = clean.substr(equals + 1).strip_edges().trim_prefix('"').trim_suffix('"')
	return pins


## What to download for `os_name` and `arch` (as `OS.get_name()` and
## `Engine.get_architecture_name()` give them), from the parsed `pins`. The result has
## `name`, `url` (the first), `urls` (all, in the order to try), `sha256`, `kind`, `binary` (relative to the install folder) and `version`; on
## failure it has only `error`.
static func asset_for(pins: Dictionary, os_name: String, arch: String) -> Dictionary:
	# Step 1: a build must exist for this system and processor.
	var platform: Dictionary = PLATFORMS.get(os_name, {})
	if platform.is_empty() or platform["arch"] != arch:
		return {"error": UNSUPPORTED_TEXT % [os_name, arch]}
	# Step 2: every pin the download needs must be present.
	for key: String in [KEY_SERIES, KEY_VERSION, KEY_BASE_URL, platform["sha_key"]]:
		if not pins.has(key) or str(pins[key]).is_empty():
			return {"error": BAD_PINS_TEXT % key}
	# Step 3: name, address and where the program ends up.
	var version: String = pins[KEY_VERSION]
	var file_name := "blender-%s-%s" % [version, platform["suffix"]]
	var urls: Array[String] = []
	var bases := PackedStringArray([pins[KEY_BASE_URL]])
	bases.append_array(str(pins.get(KEY_MIRRORS, "")).strip_edges().split(" ", false))
	for base in bases:
		urls.append("%s/Blender%s/%s" % [base.trim_suffix("/"), pins[KEY_SERIES], file_name])
	return {
		"name": file_name,
		"url": urls[0],
		"urls": urls,
		"sha256": str(pins[platform["sha_key"]]).to_lower(),
		"kind": platform["kind"],
		"binary": platform["binary"] % version if "%s" in platform["binary"] else platform["binary"],
		"version": version,
	}
