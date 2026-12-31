//! `ts-server` binary: `serve` (default) and `hash-password`.

use std::process::ExitCode;

use axum_server::Handle;
use clap::{Parser, Subcommand};
use ts_infrastructure::access::password::hash_password;
use ts_infrastructure::shared::config::Config;
use ts_server::{SHUTDOWN_GRACE, serve};

/// Personal train searcher (Renfe, Ouigo, Iryo).
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

/// Available subcommands.
#[derive(Subcommand)]
enum Command {
    /// Start the HTTPS server (default).
    Serve,
    /// Read a password twice without echo and print its Argon2id PHC hash
    /// for `TS_OWNER_PASSWORD_HASH`.
    HashPassword,
}

fn main() -> ExitCode {
    match Cli::parse().command.unwrap_or(Command::Serve) {
        Command::Serve => run_server(),
        Command::HashPassword => run_hash_password(),
    }
}

/// Loads the configuration and serves until Ctrl+C.
fn run_server() -> ExitCode {
    if let Err(error) = ts_infrastructure::shared::tracing::init() {
        eprintln!("cannot initialise logging: {error}");
        return ExitCode::FAILURE;
    }
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            tracing::error!(%error, "invalid configuration; refusing to start");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "cannot start the async runtime");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        let handle = Handle::new();
        let shutdown = handle.clone();
        tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                tracing::info!("shutting down");
                shutdown.graceful_shutdown(Some(SHUTDOWN_GRACE));
            }
        });
        match serve(config, handle).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                tracing::error!(%error, "server stopped");
                ExitCode::FAILURE
            }
        }
    })
}

/// Prompts for the password twice and prints the hash on stdout.
fn run_hash_password() -> ExitCode {
    let read = |prompt: &str| rpassword::prompt_password(prompt);
    let (first, second) = match (read("Password: "), read("Repeat password: ")) {
        (Ok(first), Ok(second)) => (first, second),
        (Err(error), _) | (_, Err(error)) => {
            eprintln!("cannot read password: {error}");
            return ExitCode::FAILURE;
        }
    };
    if first != second {
        eprintln!("passwords do not match");
        return ExitCode::FAILURE;
    }
    match hash_password(&first) {
        Ok(hash) => {
            println!("{hash}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
