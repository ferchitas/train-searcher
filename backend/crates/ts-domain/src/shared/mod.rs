//! Shared kernel: value objects, identifiers, errors and async aliases used by
//! every bounded context.

pub mod error;
pub mod future;
pub mod money;
pub mod service_date;

pub use error::DomainError;
pub use future::BoxFuture;
pub use money::Money;
pub use service_date::ServiceDate;
