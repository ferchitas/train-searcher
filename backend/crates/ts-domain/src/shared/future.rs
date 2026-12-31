//! Runtime-agnostic boxed future used by outbound ports.

use std::future::Future;
use std::pin::Pin;

/// A boxed, `Send` future. Keeps ports object-safe (`dyn`) without tying the
/// domain to an async runtime.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
