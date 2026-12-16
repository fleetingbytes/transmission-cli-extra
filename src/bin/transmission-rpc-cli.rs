//! See the full documentation in the
//! [repository](https://github.com/fleetingbytes/transmission-cli-extra/)'s readme.

use directories::ProjectDirs;
use tracing::error;
use tracing_appender::non_blocking;
use tracing_subscriber::{filter::EnvFilter, fmt, fmt::format::FmtSpan, prelude::*};
use transmission_cli_extra::{run, Error, Result};

const LOG_FILE: &str = "trace.log";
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
    let file_log_layer = fmt::layer()
        .with_writer(non_blocking_file)
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

    tracing_subscriber::registry()
        .with(stderr_log_layer.with_filter(EnvFilter::from_env(LOG_LEVEL_ENV_VAR)))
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
        std::process::exit(1);
    }
    Ok(())
}
