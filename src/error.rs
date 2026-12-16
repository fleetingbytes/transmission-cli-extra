//! Errors of `transmission-cli-extra`.

use std::{env::VarError, fmt, io::Error as IoError, path::PathBuf};
use url::ParseError as UrlError;

/// An error that occurred while running the program
#[derive(Debug)]
pub enum Error {
    /// No suitable path for the project directory could be found, see [directories::ProjectDirs]
    NoDirectory(String),
    /// Wraps [std::io::Error]
    Io(IoError),
    /// Wraps [url::ParseError]
    Url(UrlError),
    /// An environment variable is set but is not valid Unicode
    EnvVar {
        /// Name of the environment variable
        name: String,
        /// The error returned by [std::env::var]
        source: VarError,
    },
    /// The configuration file could not be read or parsed
    Config {
        /// Path of the configuration file
        path: PathBuf,
        /// The error reported by `confy`
        source: confy::ConfyError,
    },
    /// The RPC server answered, but reported that the request failed
    RpcResult(String),
    /// Wraps errors returned by the `transmission-rpc` crate
    TransmissionRpc(Box<dyn std::error::Error + Send + Sync>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            Error::NoDirectory(text) => f.write_str(text),
            Error::Io(io_error) => fmt::Display::fmt(io_error, f),
            Error::Url(url_error) => write!(f, "invalid RPC URL: {url_error}"),
            Error::EnvVar { name, source } => write!(f, "environment variable {name}: {source}"),
            Error::Config { path, source } => {
                write!(f, "configuration file {}: {source}", path.display())
            }
            Error::RpcResult(result) => write!(f, "Transmission RPC error: {result}"),
            Error::TransmissionRpc(trpc_error) => {
                write!(f, "Transmission RPC request failed: {trpc_error}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::NoDirectory(_) => None,
            Error::Io(io_error) => Some(io_error),
            Error::Url(url_error) => Some(url_error),
            Error::EnvVar { source, .. } => Some(source),
            Error::Config { source, .. } => Some(source),
            Error::RpcResult(_) => None,
            Error::TransmissionRpc(trpc_error) => Some(trpc_error.as_ref()),
        }
    }
}

impl From<IoError> for Error {
    fn from(value: IoError) -> Self {
        Error::Io(value)
    }
}

impl From<UrlError> for Error {
    fn from(value: UrlError) -> Self {
        Error::Url(value)
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for Error {
    fn from(value: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Error::TransmissionRpc(value)
    }
}
