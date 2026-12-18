"""Species shares and variant picks from a tree band's mix (T-89)."""

import numpy as np

from stb_plus.scatter.bands import pick_variants, share_of, species_columns


def test_species_columns_and_shares_follow_the_species_order():
    species = ("pine", "pine", "broadleaf")
    assert species_columns(species).tolist() == [1, 1, 0]
    mix = np.array([[0.2, 0.5, 0.2, 0.1], [0.0, 0.0, 0.0, 1.0]])
    assert np.allclose(share_of(species, mix), [0.7, 0.0])


def test_a_pick_follows_the_mix_and_splits_a_species_between_its_variants():
    species = ("pine", "pine", "broadleaf")
    mix = np.tile([0.5, 0.5, 0.0, 0.0], (4, 1))
    draw = np.array([0.1, 0.3, 0.6, 0.9])
    assert pick_variants(species, mix, draw).tolist() == [0, 1, 2, 2]


def test_a_mix_with_none_of_the_species_picks_evenly():
    mix = np.array([[0.0, 0.0, 0.0, 1.0]] * 3)
    assert pick_variants(("pine", "cypress"), mix, np.array([0.1, 0.6, 0.999])).tolist() == [
        0,
        1,
        1,
    ]
