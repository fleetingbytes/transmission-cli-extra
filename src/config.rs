//! Connection settings: the RPC URL and, later, the RPC credentials.
//!
//! The URL is taken from the first of these that is set:
//! 1. the `-U`/`--url` command-line option,
//! 2. the `url` key of the configuration file,
//! 3. the default [`DEFAULT_URL`].

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// RPC URL used when neither the command line nor the configuration file sets one.
pub const DEFAULT_URL: &str = "http://127.0.0.1:9091/transmission/rpc";

/// Name of the configuration file inside the project's configuration directory.
const CONFIG_FILE_NAME: &str = "config.toml";

/// Contents of the TOML configuration file. Every key is optional.
#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct FileConfig {
    /// Transmission RPC URL
    pub(crate) url: Option<String>,
}

impl fmt::Debug for FileConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileConfig")
            .field("url", &self.url)
            .finish()
    }
}

/// Connection settings after applying the precedence rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// Transmission RPC URL
    pub(crate) url: String,
}

/// Returns the first candidate that is set and not empty.
fn first_set<'a>(candidates: impl IntoIterator<Item = Option<&'a str>>) -> Option<&'a str> {
    candidates
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
}

/// Applies the precedence rules: command line > configuration file > default.
pub(crate) fn resolve(cli_url: Option<&str>, file: &FileConfig) -> Settings {
    Settings {
        url: first_set([cli_url, file.url.as_deref()])
            .unwrap_or(DEFAULT_URL)
            .to_owned(),
    }
}

/// Returns the platform-specific path of the configuration file:
///
/// - Linux and FreeBSD: `$XDG_CONFIG_HOME/transmission-cli-extra/config.toml`, or `~/.config/transmission-cli-extra/config.toml`
/// - macOS: `~/Library/Application Support/transmission-cli-extra/config.toml`
/// - Windows: `%APPDATA%\transmission-cli-extra\config\config.toml`
pub(crate) fn config_file_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME")).ok_or_else(|| {
        Error::NoDirectory(
            "no valid home directory path could be retrieved from the operating system".to_string(),
        )
    })?;
    Ok(dirs.config_dir().join(CONFIG_FILE_NAME))
}

/// Reads the configuration file at `path`. A missing file yields the default
/// (empty) configuration; the file is never created by the program.
pub(crate) fn load_file_config(path: &Path) -> Result<FileConfig> {
    match fs::metadata(path) {
        Ok(_) => confy::load_path(path).map_err(|source| Error::Config {
            path: path.to_path_buf(),
            source,
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(FileConfig::default()),
        Err(e) => Err(e.into()),
    }
}

/// Loads the configuration file from its platform-specific location.
///
/// If that location cannot be determined (no home directory), the default
/// (empty) configuration is used.
pub(crate) fn load() -> Result<FileConfig> {
    match config_file_path() {
        Ok(path) => load_file_config(&path),
        Err(_) => Ok(FileConfig::default()),
    }
}

/// Resolves the connection settings from the command-line URL, the environment
/// and the configuration file.
pub(crate) fn settings(cli_url: Option<&str>) -> Result<Settings> {
    let file = load()?;
    Ok(resolve(cli_url, &file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(url: Option<&str>) -> FileConfig {
        FileConfig {
            url: url.map(str::to_owned),
        }
    }

    #[test]
    fn cli_url_wins_over_config_file() {
        let settings = resolve(
            Some("http://cli:9091/transmission/rpc"),
            &file(Some("http://file:9091/transmission/rpc")),
        );
        assert_eq!(settings.url, "http://cli:9091/transmission/rpc");
    }

    #[test]
    fn config_file_url_is_used_without_cli_url() {
        let settings = resolve(None, &file(Some("http://file:9091/transmission/rpc")));
        assert_eq!(settings.url, "http://file:9091/transmission/rpc");
    }

    #[test]
    fn default_url_is_used_when_nothing_is_set() {
        assert_eq!(resolve(None, &file(None)).url, DEFAULT_URL);
    }

    #[test]
    fn empty_values_are_ignored() {
        let settings = resolve(Some(""), &file(Some("http://file:9091/transmission/rpc")));
        assert_eq!(settings.url, "http://file:9091/transmission/rpc");
        assert_eq!(resolve(Some(""), &file(Some(""))).url, DEFAULT_URL);
    }

    #[test]
    fn missing_config_file_gives_defaults_and_is_not_created() {
        let dir = std::env::temp_dir().join(format!("tce-missing-{}", std::process::id()));
        let path = dir.join("config.toml");
        let config = load_file_config(&path).unwrap();
        assert_eq!(config, FileConfig::default());
        assert!(!path.exists());
        assert!(!dir.exists());
    }

    #[test]
    fn config_file_is_parsed_as_toml() {
        let dir = std::env::temp_dir().join(format!("tce-parse-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        fs::write(&path, "url = \"http://file:9091/transmission/rpc\"\n").unwrap();
        let config = load_file_config(&path).unwrap();
        assert_eq!(
            config.url.as_deref(),
            Some("http://file:9091/transmission/rpc")
        );

        fs::write(&path, "").unwrap();
        assert_eq!(load_file_config(&path).unwrap(), FileConfig::default());

        fs::write(&path, "url = [\n").unwrap();
        assert!(matches!(load_file_config(&path), Err(Error::Config { .. })));
        fs::remove_dir_all(&dir).unwrap();
    }
}
