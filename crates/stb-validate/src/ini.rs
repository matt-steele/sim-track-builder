//! A strict reader for AC's `.ini` files, so a file AC would misread is reported.
//!
//! AC's format: `[SECTION]` headers, `KEY=VALUE` lines, and comments starting
//! with `;`, `#` or `//`, on their own line or after a value. Line endings may be
//! CRLF (as in every Mugello file) or LF. A UTF-8 byte order mark is allowed.

use std::fmt;

/// Characters or strings that start a comment.
const COMMENT_MARKERS: [&str; 3] = [";", "#", "//"];
/// UTF-8 byte order mark some editors add.
const BOM: char = '\u{feff}';

/// One `[NAME]` section with its entries in file order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Section {
    /// The section name, without brackets.
    pub name: String,
    /// `(key, value)` pairs, both trimmed, in file order.
    pub entries: Vec<(String, String)>,
}

impl Section {
    /// The value of the first entry named `key` (exact match, as AC is case sensitive).
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The value of `key` as a number, if present and numeric.
    #[must_use]
    pub fn number(&self, key: &str) -> Option<f64> {
        self.get(key)?.parse().ok()
    }
}

/// A parsed `.ini` file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ini {
    /// Sections in file order.
    pub sections: Vec<Section>,
}

impl Ini {
    /// The first section named `name`.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }
}

/// Why an `.ini` file could not be parsed; holds the 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IniError {
    /// The bytes are not UTF-8.
    NotText,
    /// A `KEY=VALUE` line before any section header.
    EntryOutsideSection(usize),
    /// A line that is neither a header, an entry, a comment nor blank.
    BadLine(usize),
    /// A header with an empty name or no closing bracket.
    BadHeader(usize),
    /// An entry with an empty key.
    EmptyKey(usize),
}

impl fmt::Display for IniError {
    /// A one-line description naming the line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::NotText => write!(f, "not UTF-8 text"),
            Self::EntryOutsideSection(n) => write!(f, "line {n}: entry before any [SECTION]"),
            Self::BadLine(n) => write!(f, "line {n}: expected [SECTION] or KEY=VALUE"),
            Self::BadHeader(n) => write!(f, "line {n}: malformed [SECTION] header"),
            Self::EmptyKey(n) => write!(f, "line {n}: entry has no key"),
        }
    }
}

impl std::error::Error for IniError {}

/// The line with any trailing comment removed, trimmed.
fn strip_comment(line: &str) -> &str {
    // Cut at the earliest comment marker, wherever it is.
    let cut = COMMENT_MARKERS
        .iter()
        .filter_map(|m| line.find(m))
        .min()
        .unwrap_or(line.len());
    line[..cut].trim()
}

/// Parses `.ini` bytes.
///
/// # Errors
/// The first [`IniError`] found.
pub fn parse_ini(bytes: &[u8]) -> Result<Ini, IniError> {
    let text = std::str::from_utf8(bytes).map_err(|_| IniError::NotText)?;
    let text = text.strip_prefix(BOM).unwrap_or(text);
    let mut ini = Ini::default();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = strip_comment(raw);
        // Blank and comment-only lines carry nothing.
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .ok_or(IniError::BadHeader(number))?;
            ini.sections.push(Section {
                name: name.to_owned(),
                entries: Vec::new(),
            });
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(IniError::BadLine(number))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(IniError::EmptyKey(number));
        }
        let section = ini
            .sections
            .last_mut()
            .ok_or(IniError::EntryOutsideSection(number))?;
        section
            .entries
            .push((key.to_owned(), value.trim().to_owned()));
    }
    Ok(ini)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sections_entries_and_comments() {
        // CRLF, a BOM, blank lines, and every comment style.
        let text = "\u{feff}; header comment\r\n[MODEL_0]\r\nFILE=a.kn5 ; trailing\r\n\r\n# hash\r\n// slashes\r\n[ B ]\r\nX = 1.5\r\nEMPTY=\r\n";
        let ini = parse_ini(text.as_bytes()).unwrap();
        assert_eq!(ini.sections.len(), 2);
        let model = ini.section("MODEL_0").unwrap();
        assert_eq!(model.get("FILE"), Some("a.kn5"));
        assert_eq!(model.get("MISSING"), None);
        let b = ini.section("B").unwrap();
        assert_eq!(b.number("X"), Some(1.5));
        assert_eq!(b.get("EMPTY"), Some(""));
        assert_eq!(b.number("EMPTY"), None);
        assert!(ini.section("C").is_none());
    }

    #[test]
    fn reports_the_line_of_each_problem() {
        // Each malformed shape maps to its own error and line.
        assert_eq!(parse_ini(b"X=1"), Err(IniError::EntryOutsideSection(1)));
        assert_eq!(parse_ini(b"[A]\nnonsense"), Err(IniError::BadLine(2)));
        assert_eq!(parse_ini(b"[A"), Err(IniError::BadHeader(1)));
        assert_eq!(parse_ini(b"[ ]"), Err(IniError::BadHeader(1)));
        assert_eq!(parse_ini(b"[A]\n\n=3"), Err(IniError::EmptyKey(3)));
        assert_eq!(parse_ini(&[0xff, 0xfe]), Err(IniError::NotText));
    }

    #[test]
    fn errors_name_their_line() {
        // Every message is one line and names the line number where there is one.
        assert!(IniError::BadLine(4).to_string().contains("line 4"));
        assert!(IniError::BadHeader(2).to_string().contains("line 2"));
        assert!(IniError::EmptyKey(9).to_string().contains("line 9"));
        assert!(
            IniError::EntryOutsideSection(1)
                .to_string()
                .contains("line 1")
        );
        assert_eq!(IniError::NotText.to_string(), "not UTF-8 text");
    }

    #[test]
    fn comments_cut_at_the_first_marker() {
        // The earliest marker wins, whichever kind it is.
        assert_eq!(strip_comment("  a=1 // x ; y"), "a=1");
        assert_eq!(strip_comment("b=2 # z"), "b=2");
        assert_eq!(strip_comment("c=3"), "c=3");
    }
}
