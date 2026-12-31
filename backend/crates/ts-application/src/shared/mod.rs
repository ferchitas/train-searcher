//! Cross-context application building blocks.

pub mod dispatcher;
pub mod error;

pub use dispatcher::{Command, CommandHandler, Dispatcher, Query, QueryHandler};
pub use error::ApplicationError;
