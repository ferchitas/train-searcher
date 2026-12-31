//! Domain error: a stable code plus a human-readable message. No HTTP concepts.

use std::fmt;

/// Error codes of the shared kernel (`DOM_SHARED_*`).
pub mod codes {
    /// Unknown operator name.
    pub const UNKNOWN_OPERATOR: &str = "DOM_SHARED_001";
    /// Negative amount of money.
    pub const INVALID_MONEY: &str = "DOM_SHARED_002";
    /// Invalid or malformed calendar date.
    pub const INVALID_DATE: &str = "DOM_SHARED_003";
    /// Invalid or malformed clock time.
    pub const INVALID_TIME: &str = "DOM_SHARED_004";
    /// Negative timestamp.
    pub const INVALID_TIMESTAMP: &str = "DOM_SHARED_005";
    /// Empty train type.
    pub const INVALID_TRAIN_TYPE: &str = "DOM_SHARED_006";
    /// City id that is not a lowercase slug.
    pub const INVALID_CITY_ID: &str = "DOM_SHARED_007";
    /// Owner id that is not positive.
    pub const INVALID_OWNER_ID: &str = "DOM_SHARED_008";
}

/// A violated domain rule, identified by a stable `DOM_*` code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainError {
    code: &'static str,
    message: String,
}

impl DomainError {
    /// Creates an error with the given `DOM_*` code and message.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// Stable error code, e.g. `DOM_SEARCH_001`.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Human-readable description of the violated rule.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for DomainError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_code_and_message() {
        let error = DomainError::new(codes::UNKNOWN_OPERATOR, "unknown operator: x");

        assert_eq!(error.code(), "DOM_SHARED_001");
        assert_eq!(error.message(), "unknown operator: x");
        assert_eq!(error.to_string(), "DOM_SHARED_001: unknown operator: x");
    }
}
