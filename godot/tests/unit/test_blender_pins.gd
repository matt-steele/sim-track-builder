## Unit tests for ui/shell/blender_pins.gd.
extends "res://tests/unit_test.gd"

const BlenderPins := preload("res://ui/shell/blender_pins.gd")

const PINS_TEXT := """# comment
BLENDER_SERIES=5.2
BLENDER_VERSION=5.2.6
BLENDER_LINUX_SHA256=AA
BLENDER_WINDOWS_SHA256=bb
BLENDER_MACOS_ARM64_SHA256=cc
BLENDER_BASE_URL=https://example.test/release
"""


func test_parse_reads_pairs_and_skips_comments_and_blank_lines() -> void:
	var pins := BlenderPins.parse(PINS_TEXT + "\nnot a pin\n")
	check(pins["BLENDER_VERSION"] == "5.2.6", "version")
	check(pins["BLENDER_BASE_URL"] == "https://example.test/release", "url keeps its colon")
	check(not pins.has("# comment") and pins.size() == 6, "size %d" % pins.size())


func test_each_system_gets_its_own_download() -> void:
	var pins := BlenderPins.parse(PINS_TEXT)
	var win := BlenderPins.asset_for(pins, "Windows", "x86_64")
	check(win["url"] == "https://example.test/release/Blender5.2/blender-5.2.6-windows-x64.zip", "url %s" % win)
	check(win["sha256"] == "bb" and win["kind"] == "archive", "sha and kind")
	check(win["binary"] == "blender-5.2.6-windows-x64/blender.exe", "windows binary")
	var linux := BlenderPins.asset_for(pins, "Linux", "x86_64")
	check(linux["sha256"] == "aa", "checksum is lower case")
	var mac := BlenderPins.asset_for(pins, "macOS", "arm64")
	check(mac["kind"] == "dmg" and mac["binary"] == "Blender.app/Contents/MacOS/Blender", "mac")
	check(mac["name"] == "blender-5.2.6-macos-arm64.dmg", "mac name")


func test_an_unsupported_computer_is_explained() -> void:
	var pins := BlenderPins.parse(PINS_TEXT)
	check(BlenderPins.asset_for(pins, "macOS", "x86_64").has("error"), "intel mac")
	check(BlenderPins.asset_for(pins, "Plan9", "x86_64").has("error"), "unknown system")


func test_a_missing_pin_is_reported_by_name() -> void:
	var pins := BlenderPins.parse(PINS_TEXT)
	pins.erase("BLENDER_WINDOWS_SHA256")
	var result := BlenderPins.asset_for(pins, "Windows", "x86_64")
	check(result["error"] == BlenderPins.BAD_PINS_TEXT % "BLENDER_WINDOWS_SHA256", "error %s" % result)


func test_the_real_pins_file_covers_every_platform() -> void:
	var path := "res://../blender_plus/".path_join(BlenderPins.PINS_FILE)
	var pins := BlenderPins.parse(FileAccess.get_file_as_string(path))
	for entry: Array in [["Windows", "x86_64"], ["Linux", "x86_64"], ["macOS", "arm64"]]:
		var found := BlenderPins.asset_for(pins, entry[0], entry[1])
		check(not found.has("error") and found["sha256"].length() == 64, "%s: %s" % [entry[0], found])


func test_mirrors_follow_the_main_address_in_order() -> void:
	var pins := BlenderPins.parse(PINS_TEXT + "BLENDER_MIRROR_URLS=\"https://m1.test/r/ https://m2.test/r\"\n")
	var asset := BlenderPins.asset_for(pins, "Linux", "x86_64")
	check(asset["urls"].size() == 3 and asset["urls"][0] == asset["url"], "three addresses")
	check(asset["urls"][1] == "https://m1.test/r/Blender5.2/blender-5.2.6-linux-x64.tar.xz", "trailing slash trimmed")
	check(BlenderPins.asset_for(BlenderPins.parse(PINS_TEXT), "Linux", "x86_64")["urls"].size() == 1, "no mirrors is fine")
