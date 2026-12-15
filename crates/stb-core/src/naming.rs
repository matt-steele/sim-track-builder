//! AC's naming rules for the folders an export writes (T-069, EXP-1, EXP-7).
//!
//! AC finds a track by its folder name, the track id, and a multi-layout track's
//! layouts by their folder names. The AC track guide limits both to lowercase
//! `a`-`z`, digits and `_`, with the track id at most 32 characters and a layout
//! name at most 15. Every caller (the exporter, `stb-validate` and the app's
//! Export card) checks names through the one [`NameRule`] here, so they agree.

use std::fmt;

/// Track id used when the user has not chosen one, and when nothing usable is left
/// of the text they typed.
pub const DEFAULT_TRACK_ID: &str = "my_track";
/// Longest track id AC accepts (the AC track guide).
pub const MAX_TRACK_ID_LEN: usize = 32;
/// Longest layout folder name AC accepts (the AC track guide).
pub const MAX_LAYOUT_NAME_LEN: usize = 15;
/// The one character allowed besides lowercase letters and digits, and the one a
/// suggestion puts in place of anything else.
const SEPARATOR: char = '_';
/// The characters a name may use, as shown in messages.
pub const ALLOWED_DESCRIPTION: &str = "a-z, 0-9 and _";

/// The rule for the track folder name.
pub const TRACK_ID: NameRule = NameRule {
    what: "track id",
    max_len: MAX_TRACK_ID_LEN,
    fallback: DEFAULT_TRACK_ID,
};

/// The rule for a layout folder name (used once multi-layout export lands, T-048).
pub const LAYOUT_NAME: NameRule = NameRule {
    what: "layout name",
    max_len: MAX_LAYOUT_NAME_LEN,
    fallback: "main",
};

/// Why a name breaks its rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameProblem {
    /// The name is empty.
    Empty,
    /// The name is longer than the rule allows; holds its length and the limit.
    TooLong {
        /// Characters in the name.
        len: usize,
        /// Most characters allowed.
        max: usize,
    },
    /// The name holds a character outside `a`-`z`, `0`-`9` and `_`; holds the first one.
    BadChar(char),
}

impl fmt::Display for NameProblem {
    /// A short phrase for messages, such as "is empty".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One phrase per problem; each reads after the name.
        match self {
            Self::Empty => write!(f, "is empty"),
            Self::TooLong { len, max } => {
                write!(f, "is {len} characters long; at most {max} are allowed")
            }
            Self::BadChar(c) => write!(f, "has {c:?}; use only {ALLOWED_DESCRIPTION}"),
        }
    }
}

/// A name that breaks its rule: what it names, what is wrong and a name that would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameError {
    /// What the name is for, such as "track id".
    pub what: &'static str,
    /// The name as given.
    pub name: String,
    /// What is wrong with it.
    pub problem: NameProblem,
    /// The nearest name that follows the rule ([`NameRule::suggest`]).
    pub suggestion: String,
}

impl fmt::Display for NameError {
    /// One line for logs and the UI, ending with the name to use instead.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Say which name, what is wrong, then what would work.
        write!(
            f,
            "{} \"{}\" {}; try \"{}\"",
            self.what, self.name, self.problem, self.suggestion
        )
    }
}

impl std::error::Error for NameError {}

/// One of AC's folder naming rules: lowercase letters, digits and `_`, up to a length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameRule {
    /// What the name is for, used in messages.
    pub what: &'static str,
    /// Most characters allowed.
    pub max_len: usize,
    /// What [`NameRule::suggest`] gives when nothing usable is left; must follow the rule.
    pub fallback: &'static str,
}

/// Whether `c` may appear in a name.
fn allowed(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == SEPARATOR
}

impl NameRule {
    /// What is wrong with `name`, or `None` when it follows the rule.
    #[must_use]
    pub fn problem(&self, name: &str) -> Option<NameProblem> {
        // Empty first, then the first bad character, then the length (in characters,
        // so a long run of multi-byte letters reports the character, not the bytes).
        if name.is_empty() {
            return Some(NameProblem::Empty);
        }
        if let Some(c) = name.chars().find(|&c| !allowed(c)) {
            return Some(NameProblem::BadChar(c));
        }
        let len = name.chars().count();
        (len > self.max_len).then_some(NameProblem::TooLong {
            len,
            max: self.max_len,
        })
    }

    /// Checks `name` against the rule.
    ///
    /// # Errors
    /// [`NameError`] with the problem and a suggested name when `name` breaks the rule.
    pub fn check(&self, name: &str) -> Result<(), NameError> {
        match self.problem(name) {
            None => Ok(()),
            Some(problem) => Err(NameError {
                what: self.what,
                name: name.to_owned(),
                problem,
                suggestion: self.suggest(name),
            }),
        }
    }

    /// The nearest name to `raw` that follows the rule: lowercased, every other
    /// character turned into `_`, runs of `_` merged, `_` trimmed from both ends and
    /// cut to the length limit. A name that already follows the rule comes back as
    /// it is; one with nothing usable left gives the rule's fallback.
    #[must_use]
    pub fn suggest(&self, raw: &str) -> String {
        // A valid name is kept exactly, even with leading or doubled underscores.
        if self.problem(raw).is_none() {
            return raw.to_owned();
        }
        // Map each character, merging separators as we go.
        let mut out = String::with_capacity(raw.len().min(self.max_len));
        for c in raw.chars().map(|c| c.to_ascii_lowercase()) {
            let c = if allowed(c) { c } else { SEPARATOR };
            if c == SEPARATOR && (out.is_empty() || out.ends_with(SEPARATOR)) {
                continue;
            }
            out.push(c);
        }
        // Cut to length (all ASCII now, so bytes are characters), then trim the end.
        out.truncate(self.max_len);
        let trimmed = out.trim_end_matches(SEPARATOR);
        if trimmed.is_empty() {
            self.fallback.to_owned()
        } else {
            trimmed.to_owned()
        }
    }
}

#[cfg(test)]
mod tests;
