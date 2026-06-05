//! Transmission-rpc-cli Errors.

use std::{convert::From, env::VarError, fmt, io::Error as IoError};
use url::ParseError as UrlError;

/// An error that occurred during a query of the RPC API
#[derive(Debug)]
pub enum Error {
    /// No suitable path for project directory could be found, see [directories::ProjectDirs]
    NoDirectory(String),
    /// Wraps [std::io::Error]
    Io(IoError),
    /// Wraps [url::ParseError]
    Url(UrlError),
    /// Wraps [std::env::VarError]
    EnvVar(VarError),
    /// Wraps errors returned by the `transmission-rpc` crate
    TransmissionRpc(Box<dyn std::error::Error + Send + Sync>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            Error::NoDirectory(text) => fmt::Display::fmt(&format!("{}", text), f),
            Error::Io(io_error) => fmt::Display::fmt(io_error, f),
            Error::Url(url_error) => fmt::Display::fmt(url_error, f),
            Error::EnvVar(var_error) => fmt::Display::fmt(var_error, f),
            Error::TransmissionRpc(trpc_error) => fmt::Display::fmt(trpc_error, f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match *self {
            Error::NoDirectory(_) => None,
            Error::Io(ref io_error) => Some(io_error),
            Error::Url(ref url_error) => Some(url_error),
            Error::EnvVar(ref var_error) => Some(var_error),
            Error::TransmissionRpc(ref trpc_error) => Some(trpc_error.as_ref()),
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

impl From<VarError> for Error {
    fn from(value: VarError) -> Self {
        Error::EnvVar(value)
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for Error {
    fn from(value: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Error::TransmissionRpc(value)
    }
}
