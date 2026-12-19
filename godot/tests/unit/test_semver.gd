## Unit tests for addons/stbg_runtime/loader/semver.gd.
extends "res://tests/unit_test.gd"

const Semver := preload("res://addons/stbg_runtime/loader/semver.gd")


func test_parse_reads_three_numbers() -> void:
	check(Semver.parse("0.2.10") == PackedInt32Array([0, 2, 10]), "0.2.10")


func test_parse_refuses_bad_text() -> void:
	for bad in ["", "1.2", "1.2.3.4", "1.x.0", "-1.0.0", "+1.0.0", "1..0"]:
		check(Semver.parse(bad).is_empty(), "accepted '%s'" % bad)


func test_compare_orders_versions() -> void:
	var older := Semver.parse("0.1.9")
	var newer := Semver.parse("0.2.0")
	check(Semver.compare(older, newer) == -1, "older")
	check(Semver.compare(newer, older) == 1, "newer")
	check(Semver.compare(newer, Semver.parse("0.2.0")) == 0, "equal")
	check(Semver.compare(Semver.parse("1.0.0"), Semver.parse("0.99.99")) == 1, "major wins")
