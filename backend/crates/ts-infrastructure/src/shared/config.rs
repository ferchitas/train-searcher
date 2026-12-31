//! Configuration loaded from `TS_*` environment variables (quickstart.md).

use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// Minimum decoded length of `TS_SESSION_SECRET`.
const SESSION_SECRET_MIN_BYTES: usize = 64;

/// A value that must never be logged. `Debug` prints `[REDACTED]`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret<T>(T);

impl<T> Secret<T> {
    /// Wraps a secret value.
    pub fn new(value: T) -> Self {
        Self(value)
    }

    /// Gives access to the secret. Never log the result.
    pub fn expose(&self) -> &T {
        &self.0
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Invalid or incomplete configuration. The server refuses to start.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    /// A required variable is not set or is blank.
    #[error("missing required environment variable {0}")]
    Missing(&'static str),
    /// A variable has a value that cannot be used.
    #[error("invalid value for {var}: {reason}")]
    Invalid {
        /// Variable name.
        var: &'static str,
        /// Why the value was rejected (never contains the value of a secret).
        reason: String,
    },
    /// Binding to every interface without the explicit opt-in (FR-028).
    #[error("refusing to bind {0}: set TS_ALLOW_PUBLIC_BIND=true to listen on all interfaces")]
    PublicBindNotAllowed(SocketAddr),
}

/// Runtime configuration of the server.
#[derive(Debug, Clone)]
pub struct Config {
    /// Argon2id PHC hash of the owner password (`TS_OWNER_PASSWORD_HASH`).
    pub owner_password_hash: Secret<String>,
    /// Decoded session key, at least 64 bytes (`TS_SESSION_SECRET`).
    pub session_secret: Secret<Vec<u8>>,
    /// Listening address (`TS_BIND_ADDR`).
    pub bind_addr: SocketAddr,
    /// TLS certificate path (`TS_TLS_CERT`).
    pub tls_cert: PathBuf,
    /// TLS private key path (`TS_TLS_KEY`).
    pub tls_key: PathBuf,
    /// SQLite URL (`TS_DATABASE_URL`).
    pub database_url: String,
    /// Enabled provider kinds (`TS_PROVIDERS`, comma separated).
    pub providers: Vec<String>,
    /// Timeout per provider call (`TS_PROVIDER_TIMEOUT_SECS`).
    pub provider_timeout: Duration,
    /// Provider cache time-to-live (`TS_CACHE_TTL_SECS`).
    pub cache_ttl: Duration,
    /// Directory of the compiled web app (`TS_STATIC_DIR`).
    pub static_dir: PathBuf,
}

/// Default `TS_STATIC_DIR`: Angular build output, relative to `backend/`.
pub const DEFAULT_STATIC_DIR: &str = "../frontend/dist/train-searcher/browser";

impl Config {
    /// Loads the configuration from the process environment.
    ///
    /// # Errors
    /// See [`Config::from_lookup`].
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Loads the configuration through `lookup` (injectable for tests).
    ///
    /// # Errors
    /// [`ConfigError`] if a required variable is missing, a value is invalid,
    /// or the bind address is unspecified without `TS_ALLOW_PUBLIC_BIND=true`.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |name: &str| {
            lookup(name)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let required = |name: &'static str| get(name).ok_or(ConfigError::Missing(name));

        let owner_password_hash = required("TS_OWNER_PASSWORD_HASH")?;
        if !owner_password_hash.starts_with("$argon2id$") {
            return Err(invalid(
                "TS_OWNER_PASSWORD_HASH",
                "expected an Argon2id PHC string",
            ));
        }
        let session_secret = STANDARD
            .decode(required("TS_SESSION_SECRET")?)
            .map_err(|_| invalid("TS_SESSION_SECRET", "not valid base64"))?;
        if session_secret.len() < SESSION_SECRET_MIN_BYTES {
            return Err(invalid(
                "TS_SESSION_SECRET",
                format!("must decode to at least {SESSION_SECRET_MIN_BYTES} bytes"),
            ));
        }

        let bind_addr: SocketAddr = parse("TS_BIND_ADDR", get("TS_BIND_ADDR"), "127.0.0.1:8443")?;
        let allow_public: bool =
            parse("TS_ALLOW_PUBLIC_BIND", get("TS_ALLOW_PUBLIC_BIND"), "false")?;
        if bind_addr.ip().is_unspecified() && !allow_public {
            return Err(ConfigError::PublicBindNotAllowed(bind_addr));
        }

        let providers = get("TS_PROVIDERS")
            .unwrap_or_else(|| "fixture".to_owned())
            .split(',')
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect();

        Ok(Self {
            owner_password_hash: Secret::new(owner_password_hash),
            session_secret: Secret::new(session_secret),
            bind_addr,
            tls_cert: required("TS_TLS_CERT")?.into(),
            tls_key: required("TS_TLS_KEY")?.into(),
            database_url: get("TS_DATABASE_URL")
                .unwrap_or_else(|| "sqlite://data/train-searcher.db".to_owned()),
            providers,
            provider_timeout: seconds(
                "TS_PROVIDER_TIMEOUT_SECS",
                get("TS_PROVIDER_TIMEOUT_SECS"),
                "15",
            )?,
            cache_ttl: seconds("TS_CACHE_TTL_SECS", get("TS_CACHE_TTL_SECS"), "600")?,
            static_dir: get("TS_STATIC_DIR")
                .unwrap_or_else(|| DEFAULT_STATIC_DIR.to_owned())
                .into(),
        })
    }
}

fn invalid(var: &'static str, reason: impl Into<String>) -> ConfigError {
    ConfigError::Invalid {
        var,
        reason: reason.into(),
    }
}

fn parse<T: std::str::FromStr>(
    var: &'static str,
    value: Option<String>,
    default: &str,
) -> Result<T, ConfigError> {
    let value = value.unwrap_or_else(|| default.to_owned());
    value
        .parse()
        .map_err(|_| invalid(var, format!("cannot parse {value:?}")))
}

fn seconds(
    var: &'static str,
    value: Option<String>,
    default: &str,
) -> Result<Duration, ConfigError> {
    match parse::<u64>(var, value, default)? {
        0 => Err(invalid(var, "must be greater than zero")),
        secs => Ok(Duration::from_secs(secs)),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$aGFzaGhhc2hoYXNoaGFzaA";

    fn secret() -> String {
        STANDARD.encode([7u8; 64])
    }

    fn base() -> HashMap<&'static str, String> {
        HashMap::from([
            ("TS_OWNER_PASSWORD_HASH", HASH.to_owned()),
            ("TS_SESSION_SECRET", secret()),
            ("TS_TLS_CERT", "certs/lan.pem".to_owned()),
            ("TS_TLS_KEY", "certs/lan-key.pem".to_owned()),
        ])
    }

    fn load(vars: &HashMap<&'static str, String>) -> Result<Config, ConfigError> {
        Config::from_lookup(|name| vars.get(name).cloned())
    }

    fn with(key: &'static str, value: &str) -> HashMap<&'static str, String> {
        let mut vars = base();
        vars.insert(key, value.to_owned());
        vars
    }

    fn without(key: &'static str) -> HashMap<&'static str, String> {
        let mut vars = base();
        vars.remove(key);
        vars
    }

    #[test]
    fn applies_defaults_for_optional_variables() {
        let config = load(&base()).unwrap();

        assert_eq!(config.owner_password_hash.expose(), HASH);
        assert_eq!(config.session_secret.expose().len(), 64);
        assert_eq!(config.bind_addr, "127.0.0.1:8443".parse().unwrap());
        assert_eq!(config.tls_cert, PathBuf::from("certs/lan.pem"));
        assert_eq!(config.tls_key, PathBuf::from("certs/lan-key.pem"));
        assert_eq!(config.database_url, "sqlite://data/train-searcher.db");
        assert_eq!(config.providers, vec!["fixture"]);
        assert_eq!(config.provider_timeout, Duration::from_secs(15));
        assert_eq!(config.cache_ttl, Duration::from_secs(600));
        assert_eq!(config.static_dir, PathBuf::from(DEFAULT_STATIC_DIR));
    }

    #[test]
    fn reads_every_optional_variable() {
        let mut vars = base();
        vars.extend([
            ("TS_BIND_ADDR", "192.168.1.50:8443".to_owned()),
            ("TS_DATABASE_URL", "sqlite::memory:".to_owned()),
            ("TS_PROVIDERS", " fixture , renfe ,".to_owned()),
            ("TS_PROVIDER_TIMEOUT_SECS", "5".to_owned()),
            ("TS_CACHE_TTL_SECS", "60".to_owned()),
            ("TS_STATIC_DIR", "/srv/web".to_owned()),
        ]);

        let config = load(&vars).unwrap();

        assert_eq!(config.bind_addr, "192.168.1.50:8443".parse().unwrap());
        assert_eq!(config.database_url, "sqlite::memory:");
        assert_eq!(config.providers, vec!["fixture", "renfe"]);
        assert_eq!(config.provider_timeout, Duration::from_secs(5));
        assert_eq!(config.cache_ttl, Duration::from_secs(60));
        assert_eq!(config.static_dir, PathBuf::from("/srv/web"));
    }

    #[test]
    fn fails_without_password_hash_or_session_secret() {
        for var in [
            "TS_OWNER_PASSWORD_HASH",
            "TS_SESSION_SECRET",
            "TS_TLS_CERT",
            "TS_TLS_KEY",
        ] {
            assert_eq!(load(&without(var)).unwrap_err(), ConfigError::Missing(var));
        }
        assert_eq!(
            load(&with("TS_OWNER_PASSWORD_HASH", "   ")).unwrap_err(),
            ConfigError::Missing("TS_OWNER_PASSWORD_HASH")
        );
    }

    #[test]
    fn rejects_non_argon2id_hashes() {
        let error = load(&with("TS_OWNER_PASSWORD_HASH", "plain-password")).unwrap_err();

        assert!(matches!(
            error,
            ConfigError::Invalid {
                var: "TS_OWNER_PASSWORD_HASH",
                ..
            }
        ));
    }

    #[test]
    fn rejects_short_or_malformed_session_secrets() {
        let short = STANDARD.encode([1u8; 32]);
        for value in [short.as_str(), "not base64!"] {
            let error = load(&with("TS_SESSION_SECRET", value)).unwrap_err();
            assert!(matches!(
                error,
                ConfigError::Invalid {
                    var: "TS_SESSION_SECRET",
                    ..
                }
            ));
            assert!(!error.to_string().contains(value), "secret leaked in error");
        }
    }

    #[test]
    fn refuses_public_bind_without_opt_in() {
        for addr in ["0.0.0.0:8443", "[::]:8443"] {
            let error = load(&with("TS_BIND_ADDR", addr)).unwrap_err();
            assert_eq!(
                error,
                ConfigError::PublicBindNotAllowed(addr.parse().unwrap())
            );
        }
    }

    #[test]
    fn allows_public_bind_with_opt_in() {
        let mut vars = with("TS_BIND_ADDR", "0.0.0.0:8443");
        vars.insert("TS_ALLOW_PUBLIC_BIND", "true".to_owned());

        assert!(load(&vars).unwrap().bind_addr.ip().is_unspecified());
    }

    #[test]
    fn rejects_unparseable_values() {
        for (var, value) in [
            ("TS_BIND_ADDR", "localhost"),
            ("TS_ALLOW_PUBLIC_BIND", "yes"),
            ("TS_PROVIDER_TIMEOUT_SECS", "-1"),
            ("TS_PROVIDER_TIMEOUT_SECS", "0"),
            ("TS_CACHE_TTL_SECS", "ten"),
        ] {
            let error = load(&with(var, value)).unwrap_err();
            assert!(
                matches!(error, ConfigError::Invalid { var: v, .. } if v == var),
                "{var}={value}"
            );
        }
    }

    #[test]
    fn never_prints_secrets_in_debug_output() {
        let debug = format!("{:?}", load(&base()).unwrap());

        assert!(!debug.contains(HASH));
        assert!(debug.contains("[REDACTED]"));
    }

    #[test]
    fn reads_from_the_process_environment() {
        // Only checks the wiring: the test environment has no TS_* secrets.
        assert!(Config::from_env().is_err() || std::env::var("TS_OWNER_PASSWORD_HASH").is_ok());
    }
}
