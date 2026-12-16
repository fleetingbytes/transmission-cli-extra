//! See the full documentation in the
//! [repository](https://github.com/fleetingbytes/transmission-cli-extra/)'s readme.

use tracing::error;
use tracing_subscriber::{filter::EnvFilter, fmt, fmt::format::FmtSpan, prelude::*};
use transmission_cli_extra::{run, Result};

/// Directive that keeps the `transmission-rpc` crate from logging credentials.
fn transmission_rpc_off() -> tracing_subscriber::filter::Directive {
    use std::str::FromStr;
    tracing_subscriber::filter::Directive::from_str("transmission_rpc=off")
        .unwrap_or_else(|_| tracing_subscriber::filter::LevelFilter::OFF.into())
}

/// Sends log output to standard error. The level is controlled by `RUST_LOG`
/// and defaults to errors only.
fn init_tracing() {
    let stderr_log_layer = fmt::layer()
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
        .with_writer(std::io::stderr)
        .without_time()
        .pretty();

    tracing_subscriber::registry()
        // The `transmission-rpc` crate logs the configured basic-auth
        // credentials at debug level, so never print its output.
        .with(
            stderr_log_layer
                .with_filter(EnvFilter::from_default_env().add_directive(transmission_rpc_off())),
        )
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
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
