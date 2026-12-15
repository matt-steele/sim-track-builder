//! The built-in checks, one module each.
//!
//! Each check owns the files it reports on; checks that depend on another
//! check's file skip quietly when it cannot be read, so a problem is reported once.

mod data_files;
mod structure;

pub use data_files::{DataFiles, UI_LENGTH, UI_PITBOXES, json_number};
pub use structure::{RECOMMENDED, REQUIRED, Structure};

use crate::check::Check;

/// Every built-in check, cheapest first, so a broken layout is reported before heavy parsing.
#[must_use]
pub fn builtin() -> Vec<Box<dyn Check>> {
    vec![Box::new(Structure), Box::new(DataFiles)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_ids_are_unique() {
        // Ids select checks and label reports, so they must not clash.
        let ids: Vec<_> = builtin().iter().map(|c| c.id()).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(ids.len(), unique.len());
        assert!(builtin().iter().all(|c| !c.description().is_empty()));
    }
}
