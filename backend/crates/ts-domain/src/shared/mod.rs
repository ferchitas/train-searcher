//! Shared kernel: value objects, identifiers, errors and async aliases used by
//! every bounded context.

pub mod error;
pub mod future;
pub mod money;

pub use error::DomainError;
pub use future::BoxFuture;
pub use money::Money;
