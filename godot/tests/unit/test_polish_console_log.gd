## Unit tests for ui/shell/polish_console_log.gd.
extends "res://tests/unit_test.gd"

const ConsoleLog := preload("res://ui/shell/polish_console_log.gd")


func test_raw_lines_are_kept_in_order_and_announced() -> void:
	var log: RefCounted = ConsoleLog.new()
	var seen: Array = []
	log.line_added.connect(func(line: String) -> void: seen.append(line))
	log.add_raw("12:00:00 out a")
	log.add_raw("12:00:01 out b")
	check(log.text() == "12:00:00 out a\n12:00:01 out b", "text")
	check(seen == ["12:00:00 out a", "12:00:01 out b"], "announced")


func test_editor_lines_get_a_time_and_a_tag() -> void:
	var log: RefCounted = ConsoleLog.new()
	log.add("hello")
	check(log.lines[0].ends_with(" editor hello"), "tag %s" % log.lines[0])
	check(log.lines[0].find(":") == 2, "time first")


func test_the_log_is_bounded_and_can_be_cleared() -> void:
	var log: RefCounted = ConsoleLog.new()
	for i in ConsoleLog.LIMIT + 5:
		log.add_raw(str(i))
	check(log.lines.size() == ConsoleLog.LIMIT, "bounded")
	check(log.lines[0] == "5", "oldest dropped")
	log.clear()
	check(log.text().is_empty(), "cleared")
