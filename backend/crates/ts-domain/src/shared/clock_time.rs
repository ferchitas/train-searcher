//! Local wall-clock time and durations in minutes.

use std::fmt;
use std::str::FromStr;

use super::error::{DomainError, codes};

/// A duration in whole minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Minutes(u32);

impl Minutes {
    /// Creates a duration.
    pub fn new(minutes: u32) -> Self {
        Self(minutes)
    }

    /// Number of minutes.
    pub fn value(self) -> u32 {
        self.0
    }
}

/// A time of day in `Europe/Madrid`, as minutes since midnight (0..=1439).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClockTime {
    minutes: u16,
}

impl ClockTime {
    const MAX_MINUTES: u16 = 24 * 60 - 1;

    /// Creates a time from minutes since midnight.
    ///
    /// # Errors
    /// `DOM_SHARED_004` if `minutes` is greater than 1439.
    pub fn from_minutes(minutes: u16) -> Result<Self, DomainError> {
        if minutes > Self::MAX_MINUTES {
            return Err(invalid(minutes));
        }
        Ok(Self { minutes })
    }

    /// Creates a time from hours (0..=23) and minutes (0..=59).
    ///
    /// # Errors
    /// `DOM_SHARED_004` if either component is out of range.
    pub fn from_hm(hours: u8, minutes: u8) -> Result<Self, DomainError> {
        if hours > 23 || minutes > 59 {
            return Err(invalid(format!("{hours:02}:{minutes:02}")));
        }
        Ok(Self {
            minutes: u16::from(hours) * 60 + u16::from(minutes),
        })
    }

    /// Minutes since midnight.
    pub fn minutes(self) -> u16 {
        self.minutes
    }

    /// Absolute difference between two times of the same day.
    pub fn abs_diff(self, other: ClockTime) -> Minutes {
        Minutes::new(u32::from(self.minutes.abs_diff(other.minutes)))
    }
}

fn invalid(value: impl fmt::Display) -> DomainError {
    DomainError::new(codes::INVALID_TIME, format!("invalid time: {value}"))
}

impl FromStr for ClockTime {
    type Err = DomainError;

    /// Parses strict `HH:MM` (24-hour clock).
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        let well_formed = bytes.len() == 5
            && bytes[2] == b':'
            && bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 2 || b.is_ascii_digit());
        if !well_formed {
            return Err(invalid(value));
        }
        match (value[0..2].parse::<u8>(), value[3..5].parse::<u8>()) {
            (Ok(hours), Ok(minutes)) => Self::from_hm(hours, minutes),
            _ => Err(invalid(value)),
        }
    }
}

impl fmt::Display for ClockTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.minutes / 60, self.minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> ClockTime {
        text.parse().unwrap()
    }

    #[test]
    fn accepts_the_whole_day_range() {
        assert_eq!(ClockTime::from_minutes(0).unwrap().minutes(), 0);
        assert_eq!(ClockTime::from_minutes(1439).unwrap().to_string(), "23:59");
    }

    #[test]
    fn rejects_minutes_beyond_the_day() {
        assert_eq!(
            ClockTime::from_minutes(1440).unwrap_err().code(),
            "DOM_SHARED_004"
        );
    }

    #[test]
    fn rejects_out_of_range_components() {
        assert!(ClockTime::from_hm(24, 0).is_err());
        assert!(ClockTime::from_hm(23, 60).is_err());
        assert_eq!(ClockTime::from_hm(9, 5).unwrap(), at("09:05"));
    }

    #[test]
    fn parses_and_formats_hh_mm() {
        assert_eq!(at("16:30").minutes(), 990);
        assert_eq!(at("07:05").to_string(), "07:05");
    }

    #[test]
    fn rejects_malformed_text() {
        for text in ["", "7:05", "07-05", "0a:05", "24:00", "12:60", "+1:05"] {
            assert_eq!(
                text.parse::<ClockTime>().unwrap_err().code(),
                "DOM_SHARED_004",
                "{text}"
            );
        }
    }

    #[test]
    fn orders_chronologically() {
        assert!(at("08:59") < at("09:00"));
    }

    #[test]
    fn computes_the_difference_in_minutes() {
        assert_eq!(at("16:00").abs_diff(at("14:30")), Minutes::new(90));
        assert_eq!(at("14:30").abs_diff(at("16:00")).value(), 90);
        assert_eq!(at("10:00").abs_diff(at("10:00")), Minutes::default());
    }
}
