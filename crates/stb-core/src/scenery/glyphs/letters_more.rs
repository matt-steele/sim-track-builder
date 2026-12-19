//! The rest of the straight-stroke letters and the punctuation marks (T-269), in the
//! same box as the digits: 0.6 wide and 1 tall, `x` right and `y` down, in digit heights.

use super::Glyph;

/// Letters made of straight strokes, second half of the alphabet, and the marks.
pub(super) const STRAIGHT_MORE: &[(char, Glyph)] = &[
    ('V', &[&[(0.04, 0.04), (0.30, 0.96), (0.56, 0.04)]]),
    (
        'W',
        &[&[
            (0.02, 0.04),
            (0.16, 0.96),
            (0.30, 0.40),
            (0.44, 0.96),
            (0.58, 0.04),
        ]],
    ),
    (
        'X',
        &[&[(0.06, 0.04), (0.54, 0.96)], &[(0.54, 0.04), (0.06, 0.96)]],
    ),
    (
        'Y',
        &[
            &[(0.04, 0.04), (0.30, 0.50), (0.56, 0.04)],
            &[(0.30, 0.50), (0.30, 0.96)],
        ],
    ),
    (
        'Z',
        &[&[(0.06, 0.04), (0.54, 0.04), (0.06, 0.96), (0.54, 0.96)]],
    ),
    ('-', &[&[(0.10, 0.50), (0.50, 0.50)]]),
    ('.', &[&[(0.30, 0.92), (0.30, 0.96)]]),
    ('/', &[&[(0.50, 0.04), (0.10, 0.96)]]),
];
