//! Errors returned by use cases.

use std::fmt;

use ts_domain::shared::DomainError;

/// Failure of a use case, mapped to HTTP in a single infrastructure point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplicationError {
    /// A domain rule was violated (`DOM_*`).
    Domain(DomainError),
    /// An outbound port failed (`OUT_*`). `detail` is for logs only.
    Outbound {
        /// Stable `OUT_*` code.
        code: &'static str,
        /// Internal detail; never sent to the client.
        detail: String,
    },
    /// No handler was registered for the given query/command type (wiring bug).
    HandlerNotRegistered(&'static str),
}

impl From<DomainError> for ApplicationError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(error) => error.fmt(f),
            Self::Outbound { code, detail } => write!(f, "{code}: {detail}"),
            Self::HandlerNotRegistered(name) => write!(f, "no handler registered for {name}"),
        }
    }
}

impl std::error::Error for ApplicationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_every_variant() {
        let domain: ApplicationError = DomainError::new("DOM_X_001", "bad").into();
        let outbound = ApplicationError::Outbound {
            code: "OUT_PERSIST_001",
            detail: "disk".into(),
        };

        assert_eq!(domain.to_string(), "DOM_X_001: bad");
        assert_eq!(outbound.to_string(), "OUT_PERSIST_001: disk");
        assert_eq!(
            ApplicationError::HandlerNotRegistered("Q").to_string(),
            "no handler registered for Q"
        );
    }
}
