//! Where and when: a point on the earth and a calendar date, with their checks.

use serde::{Deserialize, Serialize};

/// Southmost and northmost latitude, degrees.
pub const MAX_LATITUDE_DEG: f64 = 90.0;
/// Westmost and eastmost longitude, degrees.
pub const MAX_LONGITUDE_DEG: f64 = 180.0;
/// Earliest and latest year the solar formula is good for.
pub const MIN_YEAR: i32 = 1901;
/// See [`MIN_YEAR`].
pub const MAX_YEAR: i32 = 2099;
/// Months in a year.
const MONTHS: u32 = 12;
/// Days in each month of a common year.
const MONTH_DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
/// February, which gains a day in a leap year.
const FEBRUARY: u32 = 2;

/// A place on the earth. Field names are camelCase in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeoPoint {
    /// Degrees north of the equator (negative south).
    pub latitude_deg: f64,
    /// Degrees east of Greenwich (negative west).
    pub longitude_deg: f64,
}

impl GeoPoint {
    /// Checks the latitude and longitude are on the earth (which also refuses NaN).
    ///
    /// # Errors
    /// A message naming the value out of range.
    pub fn check(&self) -> Result<(), String> {
        if !(-MAX_LATITUDE_DEG..=MAX_LATITUDE_DEG).contains(&self.latitude_deg) {
            return Err(format!(
                "the latitude must be between {MAX_LATITUDE_DEG} S and {MAX_LATITUDE_DEG} N"
            ));
        }
        if !(-MAX_LONGITUDE_DEG..=MAX_LONGITUDE_DEG).contains(&self.longitude_deg) {
            return Err(format!(
                "the longitude must be between {MAX_LONGITUDE_DEG} W and {MAX_LONGITUDE_DEG} E"
            ));
        }
        Ok(())
    }
}

/// A day of the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivilDate {
    /// The year, such as 2026.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u32,
    /// The day of the month, from 1.
    pub day: u32,
}

impl CivilDate {
    /// Whether `year` has a 29th of February.
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// The number of days in `month` of `year`; 0 for a month that does not exist.
    #[must_use]
    pub fn days_in_month(year: i32, month: u32) -> u32 {
        // Month numbers start at 1; anything else has no days.
        let Some(&days) = month
            .checked_sub(1)
            .and_then(|i| MONTH_DAYS.get(i as usize))
        else {
            return 0;
        };
        if month == FEBRUARY && Self::is_leap_year(year) {
            days + 1
        } else {
            days
        }
    }

    /// Checks the date exists and the year is one the solar formula covers.
    ///
    /// # Errors
    /// A message saying what is wrong.
    pub fn check(&self) -> Result<(), String> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&self.year) {
            return Err(format!(
                "the year must be between {MIN_YEAR} and {MAX_YEAR}"
            ));
        }
        if !(1..=MONTHS).contains(&self.month) {
            return Err(format!("the month must be between 1 and {MONTHS}"));
        }
        let last = Self::days_in_month(self.year, self.month);
        if !(1..=last).contains(&self.day) {
            return Err(format!("that month has days 1 to {last}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
