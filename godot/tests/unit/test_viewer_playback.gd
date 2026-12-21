## Unit tests for addons/stbg_viewer/viewer_playback.gd.
extends "res://tests/unit_test.gd"

const ViewerPlayback := preload("res://addons/stbg_viewer/viewer_playback.gd")


func _line(length: float) -> ViewerPlayback:
	var playback := ViewerPlayback.new()
	playback.reset(length)
	return playback


func test_speed_ms_scales_the_base_speed_and_guards_the_index() -> void:
	check_near(ViewerPlayback.speed_ms(0), ViewerPlayback.BASE_SPEED_MS, "default")
	check_near(ViewerPlayback.speed_ms(4), ViewerPlayback.BASE_SPEED_MS * 4.0, "fastest")
	check_near(ViewerPlayback.speed_ms(99), ViewerPlayback.BASE_SPEED_MS, "out of range")


func test_speed_label_drops_trailing_zeros() -> void:
	check(ViewerPlayback.speed_label(0) == "1x", ViewerPlayback.speed_label(0))
	check(ViewerPlayback.speed_label(1) == "0.25x", ViewerPlayback.speed_label(1))


func test_format_hour_rounds_to_minutes_and_wraps() -> void:
	check(ViewerPlayback.format_hour(7.5) == "07:30", "half past")
	check(ViewerPlayback.format_hour(7.9999) == "08:00", "rounds up")
	check(ViewerPlayback.format_hour(24.0) == "00:00", "wraps")
	check(ViewerPlayback.format_hour(-1.0) == "23:00", "negative")


func test_reset_starts_paused_at_zero() -> void:
	var playback := _line(100.0)
	playback.playing = true
	playback.distance_m = 50.0
	playback.reset(-5.0)
	check(not playback.playing and playback.distance_m == 0.0 and not playback.has_line(), "reset")


func test_advance_moves_only_while_playing_and_wraps() -> void:
	var playback := _line(100.0)
	playback.advance(1.0)
	check_near(playback.distance_m, 0.0, "paused")
	playback.toggle()
	playback.advance(1.0)
	check_near(playback.distance_m, ViewerPlayback.BASE_SPEED_MS, "one second")
	playback.advance(2.0)
	check_near(playback.distance_m, 20.0, "wrapped round a 100 m lap")


func test_toggle_flips_but_needs_a_line() -> void:
	var playback := _line(100.0)
	check(playback.toggle() and not playback.toggle(), "flips")
	check(not _line(0.0).toggle(), "no line, no play")


func test_fraction_and_seek_clamp() -> void:
	var playback := _line(200.0)
	playback.seek(0.25)
	check_near(playback.fraction(), 0.25, "quarter")
	playback.seek(3.0)
	check_near(playback.distance_m, 200.0, "clamped high")
	check_near(_line(0.0).fraction(), 0.0, "no line")


func test_set_speed_index_ignores_bad_values() -> void:
	var playback := _line(10.0)
	playback.set_speed_index(2)
	playback.set_speed_index(-1)
	playback.set_speed_index(50)
	check(playback.speed_index == 2, "kept")


func test_describe_reads_distance_over_length() -> void:
	var playback := _line(3200.0)
	playback.distance_m = 419.6
	check(playback.describe() == "420 / 3200 m", playback.describe())
