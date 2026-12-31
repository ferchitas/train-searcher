//! Current date and time, as seen from `Europe/Madrid`.

use crate::shared::{ClockTime, ServiceDate, Timestamp};

/// Source of "now". Injected so that rules about "today" and "the current
/// time" (FR-006) are testable.
pub trait Clock: Send + Sync {
    /// Today's service date in `Europe/Madrid`.
    fn today(&self) -> ServiceDate;

    /// Current wall-clock time in `Europe/Madrid`.
    fn now_time(&self) -> ClockTime;

    /// Current UTC instant.
    fn now(&self) -> Timestamp;
}
