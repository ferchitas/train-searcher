//! Infrastructure layer of train-searcher.
//!
//! The only layer allowed to use frameworks: inbound HTTP adapters, outbound
//! adapters (providers, SQLite), configuration, tracing and security.

pub mod access;
pub mod search;
pub mod shared;
