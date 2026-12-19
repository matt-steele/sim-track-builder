"""Small shapes and textures for the species tests."""

import numpy as np

from stb_plus.scatter import Shape

CARD_HEIGHT_M = 2.0
"""Height of the test card, metres."""


def card(width_m: float = 1.0, height_m: float = CARD_HEIGHT_M) -> Shape:
    """One upright card in the xy plane, base at y = 0, normal +z, UVs over the whole texture."""
    half = width_m / 2.0
    positions = np.array([[-half, 0, 0], [half, 0, 0], [half, height_m, 0], [-half, height_m, 0]])
    return Shape(
        positions.astype(np.float64),
        np.array([[0, 1, 2], [0, 2, 3]]),
        np.array([[0, 1], [1, 1], [1, 0], [0, 0]], dtype=np.float64),
        np.tile([0.0, 0.0, 1.0], (4, 1)),
    )


def texture(alpha: int = 255, colour: tuple[int, int, int] = (40, 160, 40)) -> np.ndarray:
    """A 4 x 4 RGBA texture of one colour and one alpha."""
    return np.tile(np.array([*colour, alpha], dtype=np.uint8), (4, 4, 1))
