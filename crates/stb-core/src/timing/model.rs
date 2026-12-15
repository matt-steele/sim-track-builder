//! The saved description of a sector line: an id and where it crosses the track.
//! Field names are camelCase (`sectorLines` in a `.stbtrack` save).

use serde::{Deserialize, Serialize};

use crate::layout::Station;

/// Most sector lines a track may have: AC reads the timing gates 1 and 2 only.
pub const MAX_SECTOR_LINES: usize = 2;
/// Prefix of sector line ids (`s1`, `s2`, ...).
pub const SECTOR_ID_PREFIX: &str = "s";

/// A line across the track where one timed sector ends and the next begins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorLine {
    /// Unique id within the document (`s1`, `s2`, ...).
    pub id: String,
    /// Where it crosses the track.
    pub at: Station,
}

impl SectorLine {
    /// A sector line `id` at `at`.
    #[must_use]
    pub fn new(id: &str, at: Station) -> Self {
        Self {
            id: id.to_owned(),
            at,
        }
    }

    /// The same line seen driving the other way: its station is measured from the
    /// other end of its element, so it stays where it is on the ground.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self::new(
            &self.id,
            Station::new(&self.at.element, 1.0 - self.at.fraction),
        )
    }
}

/// Checks a whole list: at most [`MAX_SECTOR_LINES`], unique ids, and every station a
/// fraction 0 to 1 along its element.
///
/// # Errors
/// A sentence for the user naming the first problem.
pub fn check_sector_lines(lines: &[SectorLine]) -> Result<(), String> {
    // AC reads two intermediate gates at most.
    if lines.len() > MAX_SECTOR_LINES {
        return Err(format!(
            "a track can have at most {MAX_SECTOR_LINES} sector lines"
        ));
    }
    // Ids must be unique; with two lines at most a pairwise check is enough.
    if lines
        .iter()
        .enumerate()
        .any(|(i, a)| lines[..i].iter().any(|b| b.id == a.id))
    {
        return Err("every sector line needs its own id".to_owned());
    }
    // A fraction outside 0 to 1 (or NaN) is not on its element.
    if lines.iter().any(|l| !(0.0..=1.0).contains(&l.at.fraction)) {
        return Err("a sector line must lie on its element".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
