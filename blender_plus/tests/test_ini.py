"""Ini reader: sections, comments, CRLF and malformed lines."""

import pytest

from stb_plus.core.ini import IniError, parse_ini


def test_reads_sections_in_order_with_keys_as_written():
    text = "; header\r\n[MODEL_0]\r\nFILE=a.kn5 ; note\r\n\r\n[SURFACE_0]\r\nKEY = ROAD\r\n"
    sections = parse_ini(text)
    assert [(s.name, s.values) for s in sections] == [
        ("MODEL_0", {"FILE": "a.kn5"}),
        ("SURFACE_0", {"KEY": "ROAD"}),
    ]


def test_number_and_flag_helpers():
    section = parse_ini("[S]\nFRICTION=0.97\nIS_PITLANE=1\nIS_VALID_TRACK=0\n")[0]
    assert section.number("FRICTION") == 0.97
    assert section.number("MISSING", 2.5) == 2.5
    assert section.flag("IS_PITLANE")
    assert not section.flag("IS_VALID_TRACK")
    assert not section.flag("MISSING")


def test_double_slash_comments_are_stripped():
    assert parse_ini("[S]\nA=1 // why\n")[0].values == {"A": "1"}


def test_refuses_keys_before_a_section_and_lines_without_equals():
    with pytest.raises(IniError, match="line 1"):
        parse_ini("A=1\n")
    with pytest.raises(IniError, match="line 2"):
        parse_ini("[S]\njunk\n")
