## Unit tests for ui/shell/palette_search.gd.
extends "res://tests/unit_test.gd"

const PaletteSearch := preload("res://ui/shell/palette_search.gd")


func test_score_ranks_prefix_contains_and_letters_in_order() -> void:
	check(PaletteSearch.score("kerb", "Kerbs") == PaletteSearch.PREFIX, "prefix")
	check(PaletteSearch.score("KERB", "Place default kerbs") == PaletteSearch.CONTAINS, "contains, any case")
	check(PaletteSearch.score("pdk", "Place default kerbs") == PaletteSearch.IN_ORDER, "letters in order")
	check(PaletteSearch.score("zz", "Kerbs") == PaletteSearch.NO_MATCH, "no match")
	check(PaletteSearch.score("", "Anything") == PaletteSearch.PREFIX, "empty query")


func test_filter_drops_misses_and_sorts_best_first_keeping_ties_in_order() -> void:
	var entries := [{"label": "Place default kerbs"}, {"label": "Walls"}, {"label": "Kerbs"}, {"label": "Kerb 1"}]
	var found := PaletteSearch.filter("kerb", entries)
	var labels := found.map(func(e: Dictionary) -> String: return e["label"])
	check(labels == ["Kerbs", "Kerb 1", "Place default kerbs"], "order %s" % [labels])
	check(PaletteSearch.filter("", entries).size() == 4, "empty query keeps all")
