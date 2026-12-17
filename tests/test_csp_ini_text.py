"""Deterministic INI text for CSP config files (FR-15)."""

import pytest

from stb_plus.core import parse_ini
from stb_plus.csp import IniSection, format_ini


def test_format_ini_writes_header_sections_and_crlf():
    text = format_ini(
        [IniSection("RAIN_FX", (("PUDDLES_MATERIALS", "road, runoff"),)), IniSection("B", ())],
        ["first line", ""],
    )
    assert text == (
        "; first line\r\n;\r\n\r\n[RAIN_FX]\r\nPUDDLES_MATERIALS=road, runoff\r\n\r\n[B]\r\n"
    )


def test_format_ini_reads_back_as_the_same_sections():
    sections = [
        IniSection("GRASS_FX", (("GRASS_MATERIALS", "grass"), ("MASK_RED_THRESHOLD", "0"))),
        IniSection("WEATHER_FX", (("SKY_BELOW_HORIZON", "1"),)),
    ]
    read = parse_ini(format_ini(sections, ["header"]))
    assert [(s.name, tuple(s.values.items())) for s in read] == [
        (s.name, s.values) for s in sections
    ]


def test_format_ini_without_anything_is_empty():
    assert format_ini([]) == ""


@pytest.mark.parametrize(
    ("section", "header"),
    [
        (IniSection("BAD NAME", ()), []),
        (IniSection("A]", ()), []),
        (IniSection("A", (("KEY=", "1"),)), []),
        (IniSection("A", (("KEY", "a\r\nB=2"),)), []),
        (IniSection("A", (("KEY", "a ; note"),)), []),
        (IniSection("A", (("KEY", "a // note"),)), []),
        (IniSection("A", (("KEY", "[B]"),)), []),
        (IniSection("A", ()), ["two\nlines"]),
    ],
)
def test_format_ini_refuses_text_that_would_not_read_back(section, header):
    with pytest.raises(ValueError, match=r"bad|spans"):
        format_ini([section], header)
