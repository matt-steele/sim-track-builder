"""Reference imagery (T-90; FR-25, NFR-5): the folder is sourced, licensed and listed."""

import copy
import hashlib
import json

import pytest

from checks import reference as reference_check
from stb_plus.library import (
    MAX_IMAGE_BYTES,
    PRIVATE_LICENCE,
    REFERENCE_DIR,
    REFERENCE_MANIFEST,
    crop_box,
    load_reference,
    reference_problems,
)

IMAGE = b"\x89PNG not really a picture"


def _manifest(images=(), links=()):
    return {
        "version": 1,
        "topics": {"terrain": "ground", "signage": "boards"},
        "regions": ["arid", "temperate"],
        "images": list(images),
        "links": list(links),
    }


def _image(file="terrain/a.png", **extra):
    entry = {
        "file": file, "topic": "terrain", "regions": ["arid"], "licence": "CC0-1.0",
        "lookFor": "colour patches", "sha256": hashlib.sha256(IMAGE).hexdigest(),
        "source": {"url": "https://example.org/a"},
    }  # fmt: skip
    entry.update(extra)
    return entry


def _link(**extra):
    entry = {"url": "https://example.org/b", "topic": "signage", "regions": ["any"],
             "lookFor": "board colours"}  # fmt: skip
    entry.update(extra)
    return entry


@pytest.fixture
def folder(tmp_path):
    """Writes a manifest (and `terrain/a.png`) into a temporary folder and returns it."""

    def write(raw):
        (tmp_path / "terrain").mkdir(exist_ok=True)
        (tmp_path / "terrain" / "a.png").write_bytes(IMAGE)
        (tmp_path / REFERENCE_MANIFEST).write_text(json.dumps(raw))
        return tmp_path

    return write


def test_the_repository_folder_passes_and_has_both_regions_of_terrain(capsys):
    assert reference_problems(REFERENCE_DIR) == []
    assert reference_check.main([]) == 0
    assert "0 problems" in capsys.readouterr().out
    reference = load_reference()
    for region in ("arid", "temperate"):
        images, _ = reference.matching("terrain", region)
        assert images


def test_a_clean_folder_loads_and_matches_by_topic_and_region(folder):
    root = folder(_manifest([_image()], [_link()]))
    assert reference_problems(root) == []
    reference = load_reference(root)
    assert [i.file for i in reference.matching("terrain", "arid")[0]] == ["terrain/a.png"]
    assert reference.matching("terrain", "temperate")[0] == ()
    assert len(reference.matching("terrain")[0]) == 1
    assert [link.url for link in reference.matching("signage", "temperate")[1]] == [
        "https://example.org/b"
    ]
    with pytest.raises(KeyError, match="unknown reference topic"):
        reference.matching("kerbz")


def test_an_unreadable_or_malformed_manifest_is_one_problem(tmp_path, folder):
    assert "no readable" in reference_problems(tmp_path)[0]
    (tmp_path / REFERENCE_MANIFEST).write_text("[]")
    assert "not a JSON object" in reference_problems(tmp_path)[0]
    bad = _manifest()
    bad.update(version=2, topics={"terrain": ""}, regions="arid")
    assert len(reference_problems(folder(bad))) == 3


@pytest.mark.parametrize(
    ("change", "expected"),
    [
        ({"file": "signage/a.png"}, "not in its topic's folder"),
        ({"licence": "CC-BY-4.0"}, "licence"),
        ({"licence": PRIVATE_LICENCE}, "licence"),
        ({"source": {"url": "http://example.org"}}, "no https source"),
        ({"source": "nowhere"}, "no https source"),
        ({"sha256": "0" * 64}, "does not match its sha256"),
        ({"topic": "sky", "file": "sky/a.png"}, "topic 'sky'"),
        ({"regions": ["polar"]}, "regions"),
        ({"regions": []}, "regions"),
        ({"lookFor": ""}, "lookFor"),
    ],
)
def test_each_bad_image_field_is_reported(folder, change, expected):
    problems = reference_problems(folder(_manifest([_image(**change)])))
    assert any(expected in problem for problem in problems), problems


def test_own_work_names_an_author_instead_of_a_page(folder):
    own = _image(licence="own-work", source={"author": "Matt"})
    assert reference_problems(folder(_manifest([own]))) == []
    anonymous = _image(licence="own-work", source={})
    assert "no https source" in reference_problems(folder(_manifest([anonymous])))[0]


def test_missing_wrong_type_unlisted_and_oversized_files_are_reported(folder):
    root = folder(_manifest([_image(file="terrain/b.jpg")]))
    problems = reference_problems(root)
    assert any("listed but missing" in p for p in problems)
    assert any("terrain/a.png: not listed" in p for p in problems)
    (root / "README.md").write_text("notes")
    (root / "terrain" / "c.txt").write_bytes(IMAGE)
    entry = _image(file="terrain/c.txt")
    problems = reference_problems(folder(_manifest([_image(), entry])))
    assert problems == ["terrain/c.txt: not one of ['.jpeg', '.jpg', '.png']"]
    big = b"x" * (MAX_IMAGE_BYTES + 1)
    (root / "terrain" / "a.png").write_bytes(big)
    entry = _image(sha256=hashlib.sha256(big).hexdigest())
    (root / "terrain" / "c.txt").unlink()
    (root / REFERENCE_MANIFEST).write_text(json.dumps(_manifest([entry])))
    assert "over the" in reference_problems(root)[0]
    assert reference_problems(root, private=True) == []


def test_a_private_image_may_name_who_supplied_it(folder):
    supplied = _image(licence=PRIVATE_LICENCE, source={"author": "Matt (upload)"})
    assert reference_problems(folder(_manifest([supplied])), private=True) == []


def test_a_private_folder_allows_private_images_but_not_unlisted_ones(folder):
    root = folder(_manifest([_image(licence=PRIVATE_LICENCE)]))
    assert reference_problems(root, private=True) == []
    (root / "terrain" / "new.jpg").write_bytes(IMAGE)
    assert reference_problems(root, private=True) == [
        "terrain/new.jpg: not listed in manifest.json"
    ]


def test_bad_links_and_non_object_entries_are_reported(folder):
    raw = _manifest([], [_link(url="ftp://x"), _link(topic="roads"), "not an entry"])
    problems = reference_problems(folder(raw))
    assert any("not an https URL" in p for p in problems)
    assert any("topic 'roads'" in p for p in problems)
    broken = copy.deepcopy(raw)
    broken["links"] = "nope"
    broken["images"] = [_image()]
    assert reference_problems(folder(broken)) == []


def test_crop_box_scales_fractions_and_refuses_empty_crops():
    assert crop_box((1000, 500), [0.25, 0.1, 0.75, 0.9]) == (250, 50, 750, 450)
    with pytest.raises(ValueError, match="not inside"):
        crop_box((10, 10), [0.5, 0.0, 0.5, 1.0])


def test_the_check_script_reports_problems_and_lists_a_topic(folder, capsys):
    root = folder(_manifest([_image(sha256="0")], [_link()]))
    assert reference_check.main([str(root)]) == 1
    assert "reference: terrain/a.png: does not match" in capsys.readouterr().out
    root = folder(_manifest([_image(licence=PRIVATE_LICENCE)], [_link()]))
    assert reference_check.main([str(root), "--private"]) == 0
    assert reference_check.main([str(root), "--list", "terrain", "arid"]) == 0
    out = capsys.readouterr().out
    assert "image" in out
    assert "colour patches" in out
    assert reference_check.main([str(root), "--list", "signage"]) == 0
    assert "link   https://example.org/b" in capsys.readouterr().out
    lines = reference_check.listing(root, "terrain", "temperate")
    assert lines == []
