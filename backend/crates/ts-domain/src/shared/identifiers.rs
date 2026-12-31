//! Operators, train types and identifiers.

use std::fmt;
use std::str::FromStr;

use super::error::{DomainError, codes};

/// A rail operator searched by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operator {
    /// Renfe (the only operator covered by the abono).
    Renfe,
    /// Ouigo.
    Ouigo,
    /// Iryo.
    Iryo,
}

impl Operator {
    /// All operators, in display order.
    pub const ALL: [Operator; 3] = [Operator::Renfe, Operator::Ouigo, Operator::Iryo];

    /// Contract name, e.g. `RENFE`.
    pub fn as_str(self) -> &'static str {
        match self {
            Operator::Renfe => "RENFE",
            Operator::Ouigo => "OUIGO",
            Operator::Iryo => "IRYO",
        }
    }
}

impl FromStr for Operator {
    type Err = DomainError;

    /// Parses an operator name, ignoring case and surrounding spaces.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Operator::ALL
            .into_iter()
            .find(|op| op.as_str().eq_ignore_ascii_case(value.trim()))
            .ok_or_else(|| {
                DomainError::new(
                    codes::UNKNOWN_OPERATOR,
                    format!("unknown operator: {value}"),
                )
            })
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A commercial train type, normalized to uppercase ASCII without accents
/// and with single spaces (e.g. `AVLO`, `EUROMED`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrainType(String);

impl TrainType {
    /// Normalizes and validates a train type.
    ///
    /// # Errors
    /// `DOM_SHARED_006` if the value is blank.
    pub fn new(value: &str) -> Result<Self, DomainError> {
        let normalized = value
            .split_whitespace()
            .map(|word| {
                word.chars()
                    .map(strip_accent)
                    .collect::<String>()
                    .to_uppercase()
            })
            .collect::<Vec<_>>()
            .join(" ");
        if normalized.is_empty() {
            return Err(DomainError::new(
                codes::INVALID_TRAIN_TYPE,
                "train type cannot be empty",
            ));
        }
        Ok(Self(normalized))
    }

    /// Normalized value.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn strip_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'Á' | 'À' | 'Â' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        other => other,
    }
}

impl fmt::Display for TrainType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// City identifier: a non-empty lowercase slug (`[a-z0-9-]+`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CityId(String);

impl CityId {
    /// Validates a city slug.
    ///
    /// # Errors
    /// `DOM_SHARED_007` if empty or containing characters outside `[a-z0-9-]`.
    pub fn new(value: &str) -> Result<Self, DomainError> {
        let valid = !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !valid {
            return Err(DomainError::new(
                codes::INVALID_CITY_ID,
                format!("invalid city id: {value}"),
            ));
        }
        Ok(Self(value.to_owned()))
    }

    /// Slug value.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Identity of the owner of the data (single user; defaults to `1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(i64);

impl OwnerId {
    /// Validates an owner id.
    ///
    /// # Errors
    /// `DOM_SHARED_008` if `value` is not positive.
    pub fn new(value: i64) -> Result<Self, DomainError> {
        if value <= 0 {
            return Err(DomainError::new(
                codes::INVALID_OWNER_ID,
                format!("owner id must be positive: {value}"),
            ));
        }
        Ok(Self(value))
    }

    /// Numeric value.
    pub fn value(self) -> i64 {
        self.0
    }
}

impl Default for OwnerId {
    fn default() -> Self {
        Self(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_operators_ignoring_case() {
        assert_eq!("renfe".parse::<Operator>().unwrap(), Operator::Renfe);
        assert_eq!(" OUIGO ".parse::<Operator>().unwrap(), Operator::Ouigo);
        assert_eq!("Iryo".parse::<Operator>().unwrap().to_string(), "IRYO");
    }

    #[test]
    fn rejects_unknown_operators() {
        assert_eq!(
            "alsa".parse::<Operator>().unwrap_err().code(),
            "DOM_SHARED_001"
        );
    }

    #[test]
    fn normalizes_train_types() {
        assert_eq!(TrainType::new(" Avlo ").unwrap().as_str(), "AVLO");
        assert_eq!(
            TrainType::new("Alvía").unwrap(),
            TrainType::new("ALVIA").unwrap()
        );
        assert_eq!(
            TrainType::new("media  distancia").unwrap().to_string(),
            "MEDIA DISTANCIA"
        );
        assert_eq!(TrainType::new("Ñçèüò").unwrap().as_str(), "NCEUO");
    }

    #[test]
    fn rejects_blank_train_types() {
        assert_eq!(TrainType::new("  ").unwrap_err().code(), "DOM_SHARED_006");
    }

    #[test]
    fn accepts_city_slugs() {
        let city = CityId::new("san-sebastian-2").unwrap();

        assert_eq!(city.as_str(), "san-sebastian-2");
        assert_eq!(city.to_string(), "san-sebastian-2");
    }

    #[test]
    fn rejects_invalid_city_slugs() {
        for value in ["", "Madrid", "a coruña", "a_b"] {
            assert_eq!(
                CityId::new(value).unwrap_err().code(),
                "DOM_SHARED_007",
                "{value}"
            );
        }
    }

    #[test]
    fn owner_ids_are_positive_and_default_to_one() {
        assert_eq!(OwnerId::new(7).unwrap().value(), 7);
        assert_eq!(OwnerId::new(0).unwrap_err().code(), "DOM_SHARED_008");
        assert_eq!(OwnerId::default().value(), 1);
    }
}
