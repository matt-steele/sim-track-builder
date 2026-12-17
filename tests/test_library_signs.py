"""Generated sign textures (T-46; FR-25): digits draw, signs weather, the catalogue names them."""

import json

import numpy as np
import pytest

from stb_plus.core import decode_dds
from stb_plus.library import GENERATED, catalogue_problems, load_catalogue
from stb_plus.library.glyphs import DIGITS, arc, draw_text, text_width
from stb_plus.library.hoardings import DESIGNS, SHAPES, design_panel
from stb_plus.library.signs import (
    DISTANCE_SIZE,
    DISTANCE_STYLE,
    HOARDING_SIZE,
    MARSHAL_GRID,
    MARSHAL_SIZE,
    PAINT_BLACK,
    PAINT_WHITE,
    BoardStyle,
    atlas,
    hoarding_designs,
    hoarding_panel,
    marshal_boards,
    number_board,
    weathered,
)
from test_library_catalogue import _flat_material


def test_every_digit_has_strokes_inside_its_box():
    assert set(DIGITS) == set("0123456789")
    for lines in DIGITS.values():
        points = np.vstack([np.array(line) for line in lines])
        assert points.min() >= -0.01
        assert points[:, 0].max() <= 0.61
        assert points[:, 1].max() <= 1.01


def test_arc_runs_between_its_angles():
    points = arc((0.0, 0.0), (1.0, 2.0), (0.0, 90.0))
    assert points[0] == pytest.approx((1.0, 0.0))
    assert points[-1] == pytest.approx((0.0, 2.0), abs=1e-9)


def test_draw_text_covers_the_strokes_and_nothing_far_away():
    coverage = draw_text((100, 200), "1", (100.0, 50.0, 80.0), 0.1)
    assert coverage.shape == (100, 200)
    assert coverage.max() == 1.0
    assert coverage[:, :60].max() == 0.0  # the "1" sits near the middle
    assert 0.0 < coverage.mean() < 0.2
    assert text_width("") == 0.0
    assert text_width("12") == pytest.approx(1.38)
    with pytest.raises(KeyError):
        draw_text((10, 10), "A", (5.0, 5.0, 8.0), 0.1)


def test_weathering_only_darkens_and_is_deterministic():
    flat = np.full((64, 32, 3), 200, dtype=np.uint8)
    once = weathered(flat)
    assert np.all(once <= 200)
    assert once.min() < 190  # stains and foot dirt show
    assert np.array_equal(once, weathered(flat))
    assert once[-1].mean() < once[0].mean()  # the foot is dirtiest


def test_number_board_has_a_border_and_fits_long_numbers():
    board = number_board((128, 128), "300", BoardStyle(PAINT_WHITE, PAINT_BLACK))
    assert board.shape == (128, 128, 3)
    assert board[2, 64].max() < 40  # black border
    middle = board[64]
    assert middle[10:118].min() < 40  # digits cross the middle row
    assert middle[9].max() > 150  # but stay inside the border with margin


def test_hoarding_panel_uses_the_fictional_palette():
    panel = hoarding_panel((256, 64))
    assert panel.shape == (64, 256, 3)
    blue = panel[5, 250]
    assert blue[2] > blue[0]


def test_every_hoarding_design_differs_and_every_shape_kind_is_used():
    # T-61: many different boards, each wordless and weathered its own way.
    panels = [hoarding_panel((128, 32), i) for i in range(len(DESIGNS))]
    for i, a in enumerate(panels):
        for b in panels[i + 1 :]:
            assert np.abs(a.astype(int) - b.astype(int)).mean() > 10
    used = {kind for _, _, shapes in DESIGNS for kind, _, _ in shapes}
    assert used == set(SHAPES)
    faded = design_panel(((0, 0, 0), 1.0, ()), (8, 4))
    np.testing.assert_allclose(faded[0, 0], [214.0, 208.0, 196.0])


def test_atlases_lay_cells_out_row_by_row_and_refuse_a_short_list():
    cells = [np.full((2, 3, 3), n, dtype=np.uint8) for n in range(6)]
    laid = atlas(cells, (3, 2))
    assert laid.shape == (4, 9, 3)
    assert laid[0, 3, 0] == 1
    assert laid[2, 0, 0] == 3
    with pytest.raises(ValueError, match="do not fill"):
        atlas(cells[:5], (3, 2))


def test_marshal_boards_number_every_cell_and_hoardings_fill_one_row_each():
    boards = marshal_boards()
    columns, rows = MARSHAL_GRID
    assert boards.shape == (MARSHAL_SIZE[1] * rows, MARSHAL_SIZE[0] * columns, 3)
    w, h = MARSHAL_SIZE
    first, second = boards[:h, :w], boards[:h, w : 2 * w]
    assert not np.array_equal(first, second)
    assert GENERATED["marshal_post"].grid == MARSHAL_GRID
    assert hoarding_designs().shape[0] == HOARDING_SIZE[1] * len(DESIGNS)


@pytest.mark.parametrize("name", sorted(GENERATED))
def test_every_generated_texture_builds_at_its_size(name):
    texture = GENERATED[name]
    image = decode_dds(texture.build())[0]
    assert image.shape[:2] == texture.size[::-1]


def test_catalogue_signs_name_generated_textures_and_unknown_names_are_refused(tmp_path):
    signs = [m for m in load_catalogue().materials.values() if m.use == "sign"]
    assert signs
    assert all(m.samplers["txDiffuse"].generated in GENERATED for m in signs)
    material = _flat_material()
    material["samplers"] = {"txDiffuse": {"generated": "nope"}}
    (tmp_path / "catalogue.json").write_text(
        '{"version": 1, "regions": ["arid"], "materials": ['
        + __import__("json").dumps(material)
        + "]}"
    )
    assert any("generated 'nope' is not one of" in p for p in catalogue_problems(tmp_path))


def test_alpha_shaders_refuse_an_opaque_generated_diffuse(tmp_path):
    material = _flat_material(shader="ksPerPixelAT")
    material["samplers"] = {"txDiffuse": {"generated": "hoarding"}}
    raw = {"version": 1, "regions": ["arid"], "materials": [material]}
    (tmp_path / "catalogue.json").write_text(json.dumps(raw))
    assert catalogue_problems(tmp_path) == ["m: txDiffuse: an alpha shader needs a BC3 texture"]


def test_grid_of_reads_a_generated_atlas_and_defaults_to_one_cell():
    catalogue = load_catalogue()
    assert catalogue.grid_of("sign_marshal_post") == MARSHAL_GRID
    assert catalogue.grid_of("sign_hoarding") == (1, len(DESIGNS))
    assert catalogue.grid_of("sign_distance_100") == (1, 1)
    assert catalogue.grid_of("prop_concrete") == (1, 1)


def test_braking_boards_are_wide_borderless_and_bold():
    # T-92: heavy black digits on plain white filling most of a landscape board.
    board = number_board(DISTANCE_SIZE, "300", DISTANCE_STYLE)
    assert board.shape == (256, 512, 3)
    assert board[3, 256].min() > 150  # no border band at the top
    dark = (board[128] < 60).all(axis=1)
    columns = np.flatnonzero(dark)
    assert (columns.max() - columns.min()) / 512 > 0.5  # digits span over half the width
