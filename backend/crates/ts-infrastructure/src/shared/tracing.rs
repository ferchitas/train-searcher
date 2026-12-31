//! Structured logging with redaction of sensitive fields (FR-027).
//!
//! Fields named like `password`, `cookie`, `csrf`, `authorization` or ending in
//! `secret` are printed as `[REDACTED]`. Never put secrets in the message text.

use std::fmt;

use tracing::Subscriber;
use tracing::field::{Field, Visit};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::field::RecordFields;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FormatFields, MakeWriter};

/// Replacement printed instead of a sensitive value.
pub const REDACTED: &str = "[REDACTED]";

/// Default filter when `RUST_LOG` is not set.
pub const DEFAULT_FILTER: &str = "info";

/// Whether a field name denotes a secret.
pub fn is_sensitive(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["password", "cookie", "csrf", "authorization"]
        .iter()
        .any(|word| name.contains(word))
        || name.ends_with("secret")
}

/// Field formatter that redacts sensitive fields.
#[derive(Debug, Default, Clone, Copy)]
pub struct RedactedFields;

impl<'writer> FormatFields<'writer> for RedactedFields {
    fn format_fields<R: RecordFields>(&self, writer: Writer<'writer>, fields: R) -> fmt::Result {
        let mut visitor = RedactingVisitor {
            writer,
            result: Ok(()),
            first: true,
        };
        fields.record(&mut visitor);
        visitor.result
    }
}

struct RedactingVisitor<'writer> {
    writer: Writer<'writer>,
    result: fmt::Result,
    first: bool,
}

impl RedactingVisitor<'_> {
    fn write(&mut self, field: &Field, value: &dyn fmt::Display) {
        if self.result.is_err() {
            return;
        }
        let separator = if self.first { "" } else { " " };
        self.first = false;
        self.result = if field.name() == "message" {
            write!(self.writer, "{separator}{value}")
        } else if is_sensitive(field.name()) {
            write!(self.writer, "{separator}{}={REDACTED}", field.name())
        } else {
            write!(self.writer, "{separator}{}={value}", field.name())
        };
    }
}

impl Visit for RedactingVisitor<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.write(field, &value);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.write(field, &format_args!("{value:?}"));
    }
}

/// Builds the subscriber: compact text, redacted fields, `RUST_LOG` or `filter`.
pub fn subscriber<W>(writer: W, filter: &str) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(filter));
    tracing_subscriber::fmt()
        .fmt_fields(RedactedFields)
        .with_env_filter(filter)
        .with_writer(writer)
        .finish()
}

/// Installs the global subscriber writing to stdout. Call once at start-up.
///
/// # Errors
/// If a global subscriber is already installed.
pub fn init() -> Result<(), tracing::subscriber::SetGlobalDefaultError> {
    tracing::subscriber::set_global_default(subscriber(std::io::stdout, DEFAULT_FILTER))
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Capture {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for Capture {
        type Writer = Capture;

        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    fn capture(log: impl FnOnce()) -> String {
        let output = Capture::default();
        tracing::subscriber::with_default(subscriber(output.clone(), "trace"), log);
        String::from_utf8(output.0.lock().unwrap().clone()).unwrap()
    }

    #[test]
    fn redacts_sensitive_fields() {
        let output = capture(|| {
            tracing::info!(
                password = "hunter2",
                cookie = "ts_session=abc",
                csrf_token = "tok-123",
                session_secret = "s3cr3t",
                authorization = "Bearer xyz",
                "login attempt"
            );
        });

        for secret in [
            "hunter2",
            "ts_session=abc",
            "tok-123",
            "s3cr3t",
            "Bearer xyz",
        ] {
            assert!(!output.contains(secret), "leaked {secret}: {output}");
        }
        assert!(output.contains("password=[REDACTED]"), "{output}");
        assert!(output.contains("login attempt"), "{output}");
    }

    #[test]
    fn keeps_regular_fields() {
        let output = capture(|| tracing::warn!(operator = "RENFE", attempts = 3, "slow provider"));

        assert!(
            output.contains("slow provider operator=RENFE attempts=3"),
            "{output}"
        );
    }

    #[test]
    fn redacts_fields_in_spans() {
        let output = capture(|| {
            let span = tracing::info_span!("request", cookie = "ts_session=abc", path = "/v1");
            span.in_scope(|| tracing::info!("inside"));
        });

        assert!(!output.contains("ts_session=abc"), "{output}");
        assert!(output.contains("path=/v1"), "{output}");
    }

    #[test]
    fn classifies_field_names() {
        assert!(is_sensitive("TS_SESSION_SECRET"));
        assert!(is_sensitive("X-CSRF-Token"));
        assert!(!is_sensitive("operator"));
    }

    #[test]
    fn global_init_succeeds_only_once() {
        let first = init();
        let second = init();

        assert!(first.is_ok() || second.is_err());
        assert!(second.is_err());
    }
}
