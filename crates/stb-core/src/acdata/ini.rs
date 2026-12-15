//! A tiny writer for AC's `.ini` files, and `models.ini`.

use std::fmt::{Display, Write};

/// Line ending used by every AC text file.
pub const CRLF: &str = "\r\n";

/// Builds an ini file section by section, with CRLF line endings.
#[derive(Debug, Default)]
pub struct IniWriter {
    /// The text so far.
    text: String,
    /// Whether a section has already been written, so a blank line separates the next.
    started: bool,
}

impl IniWriter {
    /// Starts a new `[name]` section, after a blank line unless it is the first.
    pub fn section(&mut self, name: &str) -> &mut Self {
        if self.started {
            self.text.push_str(CRLF);
        }
        self.started = true;
        // Writing to a String cannot fail.
        let _ = write!(self.text, "[{name}]{CRLF}");
        self
    }

    /// Adds a `key=value` line to the current section.
    pub fn entry(&mut self, key: &str, value: impl Display) -> &mut Self {
        let _ = write!(self.text, "{key}={value}{CRLF}");
        self
    }

    /// The finished text.
    #[must_use]
    pub fn finish(self) -> String {
        self.text
    }
}

/// Where every model sits: the origin.
const MODEL_POSITION: &str = "0,0,0";
/// No rotation.
const MODEL_ROTATION: &str = "0,0,0";

/// `models.ini` listing each `.kn5` file, all at the origin with no rotation.
#[must_use]
pub fn models_ini(files: &[&str]) -> String {
    // One [MODEL_n] section per file, in the order given.
    let mut ini = IniWriter::default();
    for (index, file) in files.iter().enumerate() {
        ini.section(&format!("MODEL_{index}"))
            .entry("FILE", file)
            .entry("POSITION", MODEL_POSITION)
            .entry("ROTATION", MODEL_ROTATION);
    }
    ini.finish()
}

#[cfg(test)]
mod tests;
