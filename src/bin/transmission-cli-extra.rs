//! See the full documentation in the
//! [repository](https://github.com/fleetingbytes/transmission-cli-extra/)'s readme.

use directories::ProjectDirs;
use tracing::{error, level_filters::LevelFilter, Level};
use tracing_appender::non_blocking;
use tracing_subscriber::{
    filter::{EnvFilter, Targets},
    fmt,
    fmt::format::FmtSpan,
    prelude::*,
};
use transmission_cli_extra::{run, Error, Result};

const LOG_FILE: &str = "trace.log";

/// Directive that keeps the `transmission-rpc` crate from logging credentials.
fn transmission_rpc_off() -> tracing_subscriber::filter::Directive {
    use std::str::FromStr;
    tracing_subscriber::filter::Directive::from_str("transmission_rpc=off")
        .unwrap_or_else(|_| tracing_subscriber::filter::LevelFilter::OFF.into())
}
const PKG_NAME: &str = env!("CARGO_PKG_NAME");
const LOG_LEVEL_ENV_VAR: &str = concat!(env!("PKG_NAME_UPPERCASE"), "_LOG_LEVEL");

fn init_tracing() -> Result<Vec<impl Drop>> {
    let (non_blocking_stderr, stderr_guard) = non_blocking(std::io::stderr());
    let stderr_log_layer = fmt::layer()
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
        .with_writer(non_blocking_stderr)
        .without_time()
        .pretty();

    let dirs =
        ProjectDirs::from("", "", PKG_NAME).ok_or(Error::NoDirectory("directories::ProjectDirs: no valid home directory path could be retrieved from the operating system".to_string()))?;
    let data_dir = dirs.data_dir();
    std::fs::create_dir_all(data_dir)?;
    let log_file = data_dir.join(LOG_FILE);
    let log_file_writer = std::fs::File::create(log_file)?;
    let (non_blocking_file, file_guard) = non_blocking(log_file_writer);
    // The `transmission-rpc` crate logs the configured basic-auth credentials at
    // debug level, so keep its output out of the log file.
    let file_log_layer = fmt::layer()
        .with_writer(non_blocking_file)
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
        .with_filter(
            Targets::new()
                .with_default(Level::TRACE)
                .with_target("transmission_rpc", LevelFilter::OFF),
        );

    tracing_subscriber::registry()
        // Same reason as for the log file: never print the credentials that
        // `transmission-rpc` logs at debug level.
        .with(stderr_log_layer.with_filter(
            EnvFilter::from_env(LOG_LEVEL_ENV_VAR).add_directive(transmission_rpc_off()),
        ))
        .with(file_log_layer)
        .init();

    Ok(vec![stderr_guard, file_guard])
}

#[tokio::main]
async fn main() -> Result<()> {
    let _guards = init_tracing()?;
    if let Err(e) = run().await {
        error!("{e}");
        eprintln!("Error: {e}");
        if let Some(hint) = e.hint() {
            eprintln!("{hint}");
        }
        std::process::exit(1);
    }
    Ok(())
}
