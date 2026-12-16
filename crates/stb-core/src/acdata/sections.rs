//! `data/sections.ini`: the named parts of the lap AC and Formula Libre show on the
//! timing screen and in replays, each as a share of the lap from the start line.

use super::ini::IniWriter;

/// One named part of the lap, as shares of the lap length (0 to 1) from the start line.
#[derive(Debug, Clone, PartialEq)]
pub struct LapSection {
    /// Where the part begins, 0 to 1.
    pub start: f64,
    /// Where the part ends, 0 to 1; less than `start` when it runs over the start line.
    pub end: f64,
    /// The name shown, such as `Andretti Hairpin`.
    pub text: String,
}

/// The lap's end, where a part that runs over the start line is cut in two.
const LAP_END: f64 = 1.0;
/// The lap's start.
const LAP_START: f64 = 0.0;

/// The parts as AC writes them: one that runs over the start line becomes two, as in
/// Mugello's file (`IN=0.912 OUT=1`, then `IN=0 OUT=0.087`).
fn split_at_start_line(sections: &[LapSection]) -> Vec<LapSection> {
    // A part whose end is before its start wraps; every other part is kept whole.
    sections
        .iter()
        .flat_map(|s| {
            if s.end < s.start {
                vec![
                    LapSection {
                        end: LAP_END,
                        ..s.clone()
                    },
                    LapSection {
                        start: LAP_START,
                        ..s.clone()
                    },
                ]
            } else {
                vec![s.clone()]
            }
        })
        .collect()
}

/// `sections.ini` text for `sections`, one `[SECTION_n]` each in the order given.
#[must_use]
pub fn sections_ini(sections: &[LapSection]) -> String {
    // One section per part: IN, OUT and TEXT, in Mugello's key order.
    let mut ini = IniWriter::default();
    for (index, part) in split_at_start_line(sections).iter().enumerate() {
        ini.section(&format!("SECTION_{index}"))
            .entry("IN", part.start)
            .entry("OUT", part.end)
            .entry("TEXT", &part.text);
    }
    ini.finish()
}

#[cfg(test)]
mod tests;
