//! Shared kernel: value objects, identifiers, errors and async aliases used by
//! every bounded context.

pub mod clock_time;
pub mod error;
pub mod future;
pub mod identifiers;
pub mod money;
pub mod service_date;
pub mod timestamp;

pub use clock_time::{ClockTime, Minutes};
pub use error::DomainError;
pub use future::BoxFuture;
pub use identifiers::{CityId, Operator, OwnerId, TrainType};
pub use money::Money;
pub use service_date::ServiceDate;
pub use timestamp::Timestamp;
