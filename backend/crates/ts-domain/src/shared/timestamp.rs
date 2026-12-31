//! UTC instants.

use std::fmt;

use super::error::{DomainError, codes};

/// A UTC instant in whole seconds since the Unix epoch (never negative).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    epoch_seconds: i64,
}

impl Timestamp {
    /// Creates an instant from seconds since 1970-01-01T00:00:00Z.
    ///
    /// # Errors
    /// `DOM_SHARED_005` if `epoch_seconds` is negative.
    pub fn from_epoch_seconds(epoch_seconds: i64) -> Result<Self, DomainError> {
        if epoch_seconds < 0 {
            return Err(DomainError::new(
                codes::INVALID_TIMESTAMP,
                format!("timestamp cannot be negative: {epoch_seconds}"),
            ));
        }
        Ok(Self { epoch_seconds })
    }

    /// Seconds since the Unix epoch.
    pub fn epoch_seconds(self) -> i64 {
        self.epoch_seconds
    }
}

/// Converts days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

impl fmt::Display for Timestamp {
    /// RFC 3339 in UTC, e.g. `2026-12-31T18:43:34Z`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let days = self.epoch_seconds.div_euclid(86_400);
        let secs = self.epoch_seconds.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        write!(
            f,
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            secs / 3_600,
            secs % 3_600 / 60,
            secs % 60
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(seconds: i64) -> Timestamp {
        Timestamp::from_epoch_seconds(seconds).unwrap()
    }

    #[test]
    fn rejects_negative_instants() {
        assert_eq!(
            Timestamp::from_epoch_seconds(-1).unwrap_err().code(),
            "DOM_SHARED_005"
        );
    }

    #[test]
    fn orders_chronologically() {
        assert!(ts(1) < ts(2));
        assert_eq!(ts(42).epoch_seconds(), 42);
    }

    #[test]
    fn formats_as_rfc3339_utc() {
        assert_eq!(ts(0).to_string(), "1970-01-01T00:00:00Z");
        assert_eq!(ts(1_798_742_614).to_string(), "2026-12-31T18:43:34Z");
        assert_eq!(ts(951_782_400).to_string(), "2000-02-29T00:00:00Z");
        assert_eq!(ts(1_709_251_199).to_string(), "2024-02-29T23:59:59Z");
    }
}
