//! `data/lighting.ini`: the sun's path AC lights the track with (see
//! [`ac_sun`](crate::sky::ac_sun) for what the two numbers mean).

use super::ini::IniWriter;
use crate::sky::AcSun;

/// The one section AC reads.
const SECTION: &str = "LIGHTING";

/// `lighting.ini` text for `sun`, as Mugello writes it.
#[must_use]
pub fn lighting_ini(sun: AcSun) -> String {
    let mut ini = IniWriter::default();
    ini.section(SECTION)
        .entry("SUN_PITCH_ANGLE", sun.pitch_deg)
        .entry("SUN_HEADING_ANGLE", sun.heading_deg);
    ini.finish()
}

#[cfg(test)]
mod tests;
