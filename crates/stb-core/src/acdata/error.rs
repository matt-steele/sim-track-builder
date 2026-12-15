//! The error shared by the text file writers.

use std::fmt;

/// Why a data file could not be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataError {
    /// A number is NaN, infinite, or not positive where it must be; holds its name.
    BadNumber(&'static str),
}

impl fmt::Display for DataError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadNumber(what) => write!(f, "{what} must be a finite, positive number"),
        }
    }
}

impl std::error::Error for DataError {}

/// Checks each `(name, value)` is finite and greater than zero.
///
/// # Errors
/// [`DataError::BadNumber`] naming the first value that is not.
pub(super) fn check_positive(values: &[(&'static str, f64)]) -> Result<(), DataError> {
    for &(name, value) in values {
        if !(value.is_finite() && value > 0.0) {
            return Err(DataError::BadNumber(name));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_first_bad_number() {
        // Zero, negative, NaN and infinity are all refused, the first one reported.
        assert_eq!(check_positive(&[("a", 1.0), ("b", 2.0)]), Ok(()));
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                check_positive(&[("a", 1.0), ("b", bad), ("c", bad)]),
                Err(DataError::BadNumber("b"))
            );
        }
        assert!(
            DataError::BadNumber("length")
                .to_string()
                .contains("length")
        );
    }
}
