## Unit tests for ui/shell/status_log.gd.
extends "res://tests/unit_test.gd"

const StatusLog := preload("res://ui/shell/status_log.gd")


func test_add_keeps_messages_and_skips_empty_ones() -> void:
	var log := StatusLog.new()
	log.add("", false, "10:00:00")
	check(log.entries.is_empty(), "empty message kept")
	log.add("one", false, "10:00:01")
	log.add("two", true, "10:00:02")
	check(log.entries.size() == 2 and log.entries[1]["error"], "entries %s" % [log.entries])


func test_lines_are_newest_first_with_errors_tagged_and_one_line_each() -> void:
	var log := StatusLog.new()
	log.add("fine", false, "10:00:01")
	log.add("bad\nreally", true, "10:00:02")
	var lines := log.lines()
	check(lines.size() == 2, "line count")
	check(lines[0] == "10:00:02  Error: bad really", lines[0])
	check(lines[1] == "10:00:01  fine", lines[1])


func test_history_is_bounded_and_drops_the_oldest() -> void:
	var log := StatusLog.new()
	for i in StatusLog.LIMIT + 5:
		log.add("m%d" % i, false, "t")
	check(log.entries.size() == StatusLog.LIMIT, "not bounded: %d" % log.entries.size())
	check(log.entries[0]["message"] == "m5", "oldest not dropped")


func test_text_says_when_there_is_nothing() -> void:
	var log := StatusLog.new()
	check(log.text() == StatusLog.EMPTY_TEXT, "empty text")
	log.add("x", false, "t")
	check(log.text() == "t  x", log.text())
