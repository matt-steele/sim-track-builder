"""The chain-link fence's mip chain keeps readable wires and blanks the far levels."""

import numpy as np
import pytest

from stb_plus.core import decode_dds, read_info
from stb_plus.core.dds_chain import (
    MIN_WIRE_PX,
    encode_chain_link,
    level_alpha,
    level_link,
)
from stb_plus.core.paint import ChainLink

LINK = ChainLink(cells=4, wire=0.1)


def test_wide_levels_keep_the_natural_lattice():
    assert level_link(512, LINK) == LINK
    assert level_link(128, LINK) == LINK


def test_narrow_levels_widen_wires_and_drop_cells():
    drawn = level_link(32, LINK)
    assert drawn is not None
    assert drawn.cells == 2
    assert drawn.wire * 32 / drawn.cells == pytest.approx(MIN_WIRE_PX)
    assert level_link(8, LINK).cells == 1


def test_tiny_levels_are_blank():
    assert level_link(4, LINK) is None
    assert not level_alpha(4, LINK).any()
    assert level_alpha(32, LINK).any()


def test_chain_link_dds_has_every_level_and_blank_far_alpha():
    rgb = np.full((64, 64, 3), 150, dtype=np.uint8)
    data = encode_chain_link(rgb, LINK)
    info = read_info(data)
    assert (info.width, info.mips) == (64, 7)
    levels = decode_dds(data)
    assert levels[0][:, :, 3].max() == 255
    assert levels[-1][:, :, 3].max() == 0


def test_chain_link_dds_refuses_bad_images():
    with pytest.raises(ValueError, match="need"):
        encode_chain_link(np.zeros((64, 32, 3), dtype=np.uint8), LINK)
    with pytest.raises(ValueError, match="need"):
        encode_chain_link(np.zeros((48, 48, 3), dtype=np.uint8), LINK)
