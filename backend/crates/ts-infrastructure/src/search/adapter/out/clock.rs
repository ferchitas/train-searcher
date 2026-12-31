//! `Clock` adapter backed by the system clock and the `Europe/Madrid` time zone.

use jiff::tz::TimeZone;
use ts_domain::search::port::out::Clock;
use ts_domain::shared::{ClockTime, ServiceDate, Timestamp};

/// Time zone of every service date and time.
pub const SERVICE_TIME_ZONE: &str = "Europe/Madrid";

/// System clock converted to `Europe/Madrid`.
#[derive(Debug, Clone)]
pub struct SystemClock {
    zone: TimeZone,
}

impl SystemClock {
    /// Loads the `Europe/Madrid` time zone.
    ///
    /// # Errors
    /// If the time zone database does not contain `Europe/Madrid`.
    pub fn new() -> Result<Self, jiff::Error> {
        Ok(Self {
            zone: TimeZone::get(SERVICE_TIME_ZONE)?,
        })
    }

    fn local(&self, instant: jiff::Timestamp) -> (ServiceDate, ClockTime) {
        to_local(instant, &self.zone)
    }
}

/// Converts a UTC instant to the local service date and time in `zone`.
fn to_local(instant: jiff::Timestamp, zone: &TimeZone) -> (ServiceDate, ClockTime) {
    let civil = zone.to_datetime(instant);
    let date = ServiceDate::new(civil.year() as u16, civil.month() as u8, civil.day() as u8)
        .expect("jiff always yields a valid civil date");
    let time = ClockTime::from_hm(civil.hour() as u8, civil.minute() as u8)
        .expect("jiff always yields a valid wall-clock time");
    (date, time)
}

impl Clock for SystemClock {
    fn today(&self) -> ServiceDate {
        self.local(jiff::Timestamp::now()).0
    }

    fn now_time(&self) -> ClockTime {
        self.local(jiff::Timestamp::now()).1
    }

    fn now(&self) -> Timestamp {
        Timestamp::from_epoch_seconds(jiff::Timestamp::now().as_second())
            .expect("system clock is after 1970")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn madrid() -> TimeZone {
        TimeZone::get(SERVICE_TIME_ZONE).unwrap()
    }

    fn local(utc: &str) -> (String, String) {
        let (date, time) = to_local(utc.parse().unwrap(), &madrid());
        (date.to_string(), time.to_string())
    }

    #[test]
    fn converts_winter_time_utc_plus_one() {
        assert_eq!(
            local("2027-01-15T07:30:00Z"),
            ("2027-01-15".into(), "08:30".into())
        );
    }

    #[test]
    fn converts_summer_time_utc_plus_two() {
        assert_eq!(
            local("2027-07-15T07:30:00Z"),
            ("2027-07-15".into(), "09:30".into())
        );
    }

    #[test]
    fn rolls_over_to_the_next_service_day() {
        assert_eq!(
            local("2026-12-31T23:30:00Z"),
            ("2027-01-01".into(), "00:30".into())
        );
    }

    #[test]
    fn handles_daylight_saving_transitions() {
        // 2027-03-28 01:00Z: clocks jump from 02:00 to 03:00.
        assert_eq!(
            local("2027-03-28T00:59:00Z"),
            ("2027-03-28".into(), "01:59".into())
        );
        assert_eq!(
            local("2027-03-28T01:00:00Z"),
            ("2027-03-28".into(), "03:00".into())
        );
        // 2027-10-31 01:00Z: clocks go back from 03:00 to 02:00.
        assert_eq!(
            local("2027-10-31T00:59:00Z"),
            ("2027-10-31".into(), "02:59".into())
        );
        assert_eq!(
            local("2027-10-31T01:00:00Z"),
            ("2027-10-31".into(), "02:00".into())
        );
    }

    #[test]
    fn system_clock_reports_a_consistent_now() {
        let clock = SystemClock::new().unwrap();
        let before = jiff::Timestamp::now().as_second();

        let now = clock.now().epoch_seconds();
        let (today, time) = (clock.today(), clock.now_time());

        assert!(now >= before && now - before < 5);
        let expected = to_local(jiff::Timestamp::now(), &madrid());
        assert!(today <= expected.0);
        assert!(today < expected.0 || time <= expected.1);
    }
}
