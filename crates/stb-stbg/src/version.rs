//! Format versions (semver) and the rule for which ones a reader accepts
//! (docs/stbg/README.md: same major version, no newer minor version).

use std::fmt;

/// A `major.minor.patch` version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// Breaking changes.
    pub major: u32,
    /// Additive changes.
    pub minor: u32,
    /// Fixes that change no data.
    pub patch: u32,
}

impl Version {
    /// Parses `major.minor.patch` with no leading zeros, or says why it cannot.
    ///
    /// # Errors
    /// When the text is not three dot-separated whole numbers.
    pub fn parse(text: &str) -> Result<Self, String> {
        // Split into exactly three parts and read each as a number with no leading zero.
        let parts: Vec<&str> = text.split('.').collect();
        let [major, minor, patch] = parts.as_slice() else {
            return Err(format!("`{text}` is not major.minor.patch"));
        };
        let number = |part: &str| -> Result<u32, String> {
            let leading_zero = part.len() > 1 && part.starts_with('0');
            match part.parse::<u32>() {
                Ok(value) if !leading_zero && part.bytes().all(|b| b.is_ascii_digit()) => Ok(value),
                _ => Err(format!("`{text}` is not major.minor.patch")),
            }
        };
        Ok(Self {
            major: number(major)?,
            minor: number(minor)?,
            patch: number(patch)?,
        })
    }
}

impl fmt::Display for Version {
    /// Writes `major.minor.patch`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Checks that a package written as `found` can be read by a reader of `supported`.
///
/// # Errors
/// When the major versions differ, or `found` has a newer minor version.
pub fn check_readable(found: Version, supported: Version) -> Result<(), String> {
    // Another major version changes meaning; a newer minor version may carry fields we
    // would silently drop.
    if found.major != supported.major {
        return Err(format!(
            "format {found} has another major version than this reader ({supported})"
        ));
    }
    if found.minor > supported.minor {
        return Err(format!(
            "format {found} is newer than this reader ({supported})"
        ));
    }
    Ok(())
}

/// Checks that a reader at `reader` meets a package's `min_runtime_version`.
///
/// # Errors
/// When the package asks for a newer runtime.
pub fn check_runtime(min_runtime: Version, reader: Version) -> Result<(), String> {
    // The package names the oldest runtime that reads it.
    if min_runtime > reader {
        return Err(format!(
            "needs runtime {min_runtime} or newer; this reader is {reader}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).expect("valid")
    }

    #[test]
    fn parse_reads_three_numbers_and_refuses_the_rest() {
        assert_eq!(
            v("1.20.3"),
            Version {
                major: 1,
                minor: 20,
                patch: 3
            }
        );
        for bad in ["1.2", "1.2.3.4", "01.2.3", "1.x.3", "", "1.2.-3", "1.2.+3"] {
            assert!(Version::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn display_writes_it_back() {
        assert_eq!(v("0.1.0").to_string(), "0.1.0");
    }

    #[test]
    fn check_readable_allows_older_minor_and_any_patch() {
        assert!(check_readable(v("0.1.0"), v("0.1.0")).is_ok());
        assert!(check_readable(v("0.0.9"), v("0.1.0")).is_ok());
        assert!(check_readable(v("0.1.7"), v("0.1.0")).is_ok());
        assert!(
            check_readable(v("0.2.0"), v("0.1.0"))
                .unwrap_err()
                .contains("newer")
        );
        assert!(
            check_readable(v("1.0.0"), v("0.1.0"))
                .unwrap_err()
                .contains("major")
        );
    }

    #[test]
    fn check_runtime_refuses_a_newer_minimum() {
        assert!(check_runtime(v("0.1.0"), v("0.1.0")).is_ok());
        assert!(
            check_runtime(v("0.2.0"), v("0.1.0"))
                .unwrap_err()
                .contains("0.2.0")
        );
    }
}
