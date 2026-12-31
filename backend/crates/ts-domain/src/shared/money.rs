//! Euro amounts in integer cents.

use std::fmt;
use std::ops::Add;

use super::error::{DomainError, codes};

/// A non-negative amount of euros, stored in cents (never `f64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money {
    cents: i64,
}

impl Money {
    /// Zero euros.
    pub const ZERO: Money = Money { cents: 0 };

    /// Creates an amount from cents.
    ///
    /// # Errors
    /// `DOM_SHARED_002` if `cents` is negative.
    pub fn from_cents(cents: i64) -> Result<Self, DomainError> {
        if cents < 0 {
            return Err(DomainError::new(
                codes::INVALID_MONEY,
                format!("money cannot be negative: {cents} cents"),
            ));
        }
        Ok(Self { cents })
    }

    /// Amount in cents.
    pub fn cents(self) -> i64 {
        self.cents
    }
}

impl Add for Money {
    type Output = Money;

    /// Adds two amounts, saturating at `i64::MAX` cents.
    fn add(self, other: Money) -> Money {
        Money {
            cents: self.cents.saturating_add(other.cents),
        }
    }
}

impl fmt::Display for Money {
    /// Spanish format with two decimals, e.g. `31,00 €`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} €", self.cents / 100, self.cents % 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eur(cents: i64) -> Money {
        Money::from_cents(cents).unwrap()
    }

    #[test]
    fn rejects_negative_amounts() {
        let error = Money::from_cents(-1).unwrap_err();

        assert_eq!(error.code(), "DOM_SHARED_002");
    }

    #[test]
    fn accepts_zero_and_positive_amounts() {
        assert_eq!(eur(0), Money::ZERO);
        assert_eq!(eur(3100).cents(), 3100);
    }

    #[test]
    fn adds_amounts() {
        assert_eq!(eur(3100) + eur(1995), eur(5095));
    }

    #[test]
    fn addition_saturates_instead_of_overflowing() {
        assert_eq!((eur(i64::MAX) + eur(1)).cents(), i64::MAX);
    }

    #[test]
    fn compares_amounts() {
        assert!(eur(2999) < eur(3100));
        assert_eq!(eur(3100).max(eur(100)), eur(3100));
    }

    #[test]
    fn formats_in_spanish_with_two_decimals() {
        assert_eq!(eur(3100).to_string(), "31,00 €");
        assert_eq!(eur(1905).to_string(), "19,05 €");
        assert_eq!(eur(7).to_string(), "0,07 €");
    }
}
