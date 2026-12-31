//! Typed CQRS dispatcher: routes each query/command to its single registered handler.

use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

use ts_domain::shared::BoxFuture;

use super::error::ApplicationError;

/// A read-side request. `Output` is what the handler returns on success.
pub trait Query: Send + 'static {
    /// Successful result of the query.
    type Output: Send + 'static;
}

/// A write-side request. `Output` is what the handler returns on success.
pub trait Command: Send + 'static {
    /// Successful result of the command.
    type Output: Send + 'static;
}

/// Handles one query type.
pub trait QueryHandler<Q: Query>: Send + Sync {
    /// Executes the query.
    fn handle(&self, query: Q) -> BoxFuture<'_, Result<Q::Output, ApplicationError>>;
}

/// Handles one command type.
pub trait CommandHandler<C: Command>: Send + Sync {
    /// Executes the command.
    fn handle(&self, command: C) -> BoxFuture<'_, Result<C::Output, ApplicationError>>;
}

type Registry = HashMap<TypeId, Box<dyn Any + Send + Sync>>;

/// Registry of handlers built in the composition root. Controllers only see
/// the dispatcher, never a concrete handler.
#[derive(Default)]
pub struct Dispatcher {
    queries: Registry,
    commands: Registry,
}

impl Dispatcher {
    /// Creates an empty dispatcher.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the handler for `Q`, replacing any previous one.
    pub fn register_query<Q: Query>(&mut self, handler: Arc<dyn QueryHandler<Q>>) -> &mut Self {
        self.queries.insert(TypeId::of::<Q>(), Box::new(handler));
        self
    }

    /// Registers the handler for `C`, replacing any previous one.
    pub fn register_command<C: Command>(
        &mut self,
        handler: Arc<dyn CommandHandler<C>>,
    ) -> &mut Self {
        self.commands.insert(TypeId::of::<C>(), Box::new(handler));
        self
    }

    /// Sends a query to its handler.
    ///
    /// # Errors
    /// [`ApplicationError::HandlerNotRegistered`] if no handler exists for `Q`,
    /// otherwise whatever the handler returns.
    pub async fn query<Q: Query>(&self, query: Q) -> Result<Q::Output, ApplicationError> {
        let handler = lookup::<Arc<dyn QueryHandler<Q>>>(&self.queries, TypeId::of::<Q>())
            .ok_or_else(|| ApplicationError::HandlerNotRegistered(type_name::<Q>()))?;
        handler.handle(query).await
    }

    /// Sends a command to its handler.
    ///
    /// # Errors
    /// [`ApplicationError::HandlerNotRegistered`] if no handler exists for `C`,
    /// otherwise whatever the handler returns.
    pub async fn command<C: Command>(&self, command: C) -> Result<C::Output, ApplicationError> {
        let handler = lookup::<Arc<dyn CommandHandler<C>>>(&self.commands, TypeId::of::<C>())
            .ok_or_else(|| ApplicationError::HandlerNotRegistered(type_name::<C>()))?;
        handler.handle(command).await
    }
}

fn lookup<H: Clone + 'static>(registry: &Registry, key: TypeId) -> Option<H> {
    registry.get(&key)?.downcast_ref::<H>().cloned()
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use ts_domain::shared::DomainError;

    use super::*;

    /// Polls a future that never suspends (handlers here are synchronous).
    fn run<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("test future suspended"),
        }
    }

    struct Double(u32);
    impl Query for Double {
        type Output = u32;
    }

    struct Fail;
    impl Query for Fail {
        type Output = ();
    }

    struct Rename(String);
    impl Command for Rename {
        type Output = String;
    }

    struct DoubleHandler;
    impl QueryHandler<Double> for DoubleHandler {
        fn handle(&self, query: Double) -> BoxFuture<'_, Result<u32, ApplicationError>> {
            Box::pin(async move { Ok(query.0 * 2) })
        }
    }

    struct FailHandler;
    impl QueryHandler<Fail> for FailHandler {
        fn handle(&self, _: Fail) -> BoxFuture<'_, Result<(), ApplicationError>> {
            Box::pin(async { Err(DomainError::new("DOM_TEST_001", "boom").into()) })
        }
    }

    struct RenameHandler;
    impl CommandHandler<Rename> for RenameHandler {
        fn handle(&self, command: Rename) -> BoxFuture<'_, Result<String, ApplicationError>> {
            Box::pin(async move { Ok(command.0.to_uppercase()) })
        }
    }

    fn dispatcher() -> Dispatcher {
        let mut dispatcher = Dispatcher::new();
        dispatcher
            .register_query::<Double>(Arc::new(DoubleHandler))
            .register_query::<Fail>(Arc::new(FailHandler))
            .register_command::<Rename>(Arc::new(RenameHandler));
        dispatcher
    }

    #[test]
    fn dispatches_queries_to_their_handler() {
        assert_eq!(run(dispatcher().query(Double(21))).unwrap(), 42);
    }

    #[test]
    fn dispatches_commands_to_their_handler() {
        assert_eq!(
            run(dispatcher().command(Rename("abono".into()))).unwrap(),
            "ABONO"
        );
    }

    #[test]
    fn propagates_handler_errors() {
        let error = run(dispatcher().query(Fail)).unwrap_err();

        assert!(matches!(error, ApplicationError::Domain(e) if e.code() == "DOM_TEST_001"));
    }

    #[test]
    fn fails_when_a_query_has_no_handler() {
        let error = run(Dispatcher::new().query(Double(1))).unwrap_err();

        assert!(
            matches!(error, ApplicationError::HandlerNotRegistered(name) if name.ends_with("Double"))
        );
    }

    #[test]
    fn fails_when_a_command_has_no_handler() {
        let error = run(Dispatcher::new().command(Rename(String::new()))).unwrap_err();

        assert!(
            matches!(error, ApplicationError::HandlerNotRegistered(name) if name.ends_with("Rename"))
        );
    }
}
