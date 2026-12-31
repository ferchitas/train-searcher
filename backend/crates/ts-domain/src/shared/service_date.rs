//! Calendar date of a train service.

use std::fmt;
use std::str::FromStr;

use super::error::{DomainError, codes};

/// A valid Gregorian calendar date (`Europe/Madrid` service day).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ServiceDate {
    year: u16,
    month: u8,
    day: u8,
}

impl ServiceDate {
    /// Creates a date, validating month length and leap years.
    ///
    /// # Errors
    /// `DOM_SHARED_003` if the date does not exist or the year is outside 1..=9999.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DomainError> {
        let valid = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && day >= 1
            && day <= days_in_month(year, month);
        if !valid {
            return Err(invalid(format!("{year:04}-{month:02}-{day:02}")));
        }
        Ok(Self { year, month, day })
    }

    /// Year.
    pub fn year(self) -> u16 {
        self.year
    }

    /// Month (1..=12).
    pub fn month(self) -> u8 {
        self.month
    }

    /// Day of month (1..=31).
    pub fn day(self) -> u8 {
        self.day
    }
}

fn is_leap(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn invalid(value: impl fmt::Display) -> DomainError {
    DomainError::new(codes::INVALID_DATE, format!("invalid date: {value}"))
}

impl FromStr for ServiceDate {
    type Err = DomainError;

    /// Parses strict `YYYY-MM-DD`.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        let well_formed = bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
        if !well_formed {
            return Err(invalid(value));
        }
        let number = |range: std::ops::Range<usize>| value[range].parse::<u16>();
        match (number(0..4), number(5..7), number(8..10)) {
            (Ok(year), Ok(month), Ok(day)) => Self::new(year, month as u8, day as u8),
            _ => Err(invalid(value)),
        }
    }
}

impl fmt::Display for ServiceDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_dates() {
        let date = ServiceDate::new(2027, 1, 15).unwrap();

        assert_eq!((date.year(), date.month(), date.day()), (2027, 1, 15));
    }

    #[test]
    fn rejects_impossible_dates() {
        for (y, m, d) in [
            (2027, 0, 1),
            (2027, 13, 1),
            (2027, 1, 0),
            (2027, 4, 31),
            (0, 1, 1),
        ] {
            let error = ServiceDate::new(y, m, d).unwrap_err();
            assert_eq!(error.code(), "DOM_SHARED_003", "{y}-{m}-{d}");
        }
    }

    #[test]
    fn handles_leap_years() {
        assert!(ServiceDate::new(2028, 2, 29).is_ok());
        assert!(ServiceDate::new(2000, 2, 29).is_ok());
        assert!(ServiceDate::new(2027, 2, 29).is_err());
        assert!(ServiceDate::new(2100, 2, 29).is_err());
    }

    #[test]
    fn orders_chronologically() {
        let a: ServiceDate = "2026-12-31".parse().unwrap();
        let b: ServiceDate = "2027-01-01".parse().unwrap();

        assert!(a < b);
    }

    #[test]
    fn parses_and_formats_iso_dates() {
        let date: ServiceDate = "2027-03-09".parse().unwrap();

        assert_eq!(date, ServiceDate::new(2027, 3, 9).unwrap());
        assert_eq!(date.to_string(), "2027-03-09");
    }

    #[test]
    fn rejects_malformed_text() {
        for text in [
            "",
            "2027-3-09",
            "2027/03/09",
            "2027-03-0a",
            "+027-03-09",
            "2027-02-30",
        ] {
            let error = text.parse::<ServiceDate>().unwrap_err();
            assert_eq!(error.code(), "DOM_SHARED_003", "{text}");
        }
    }
}
