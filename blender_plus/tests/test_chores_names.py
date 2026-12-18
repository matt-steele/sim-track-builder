"""Chores: slice names, slugs, PR titles and delivered file names."""

import pytest

from stb_plus.chores import (
    ChoreError,
    check_pr_title,
    check_slice_name,
    delivered_name,
    slice_slug,
)


def test_slice_names_need_a_feature_and_an_outcome():
    assert check_slice_name("  Pit lane: reverse direction ") == "Pit lane: reverse direction"
    for bad in ("Pit lane", "pit lane: reverse", "A", "Pit lane:reverse", "Slice C"):
        with pytest.raises(ChoreError):
            check_slice_name(bad)


def test_slugs_are_hyphenated_and_keep_apostrophe_words_whole():
    assert slice_slug("Terrain: land-cover ground beyond the editor's") == (
        "terrain-land-cover-ground-beyond-the-editors"
    )
    assert slice_slug("Export speed and size: faster export, smaller kn5") == (
        "export-speed-and-size-faster-export-smaller-kn5"
    )


def test_long_slugs_are_cut_at_a_word():
    slug = slice_slug("Feature: " + "word " * 40)
    assert len(slug) <= 80
    assert not slug.endswith("-")
    assert slug.endswith("word")


def test_pr_titles_carry_the_slice_and_position():
    assert check_pr_title("Chores: scripted delivery (1/2): the delivery script") == (
        "Chores: scripted delivery",
        1,
        2,
    )
    for bad in ("Chores: x (3/2): y", "Chores: x: y", "chores: x (1/1): y"):
        with pytest.raises(ChoreError):
            check_pr_title(bad)


def test_delivered_names_carry_track_what_ref_and_commit():
    assert delivered_name("cholla_ridge", "ac.zip", "main", "7d77ed2abc") == (
        "cholla_ridge_ac_main_7d77ed2.zip"
    )
    assert delivered_name("cholla_ridge", "aerial.png", "claude/x", "abc1234") == (
        "cholla_ridge_aerial_claude-x_abc1234.png"
    )
