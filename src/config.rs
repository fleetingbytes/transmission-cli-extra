//! Connection settings: the RPC URL and the RPC credentials.
//!
//! Each setting is taken from the first of these sources that sets it:
//! 1. the command line (`-U`/`--url`, for the URL only),
//! 2. the environment (`TRANSMISSION_RPC_URL`, `TRANSMISSION_RPC_USER`,
//!    `TRANSMISSION_RPC_PASSWORD`),
//! 3. the configuration file (`url`, `user`, `password`),
//! 4. the default ([`DEFAULT_URL`] for the URL, no credentials otherwise).

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// RPC URL used when neither the command line, the environment nor the
/// configuration file sets one.
pub(crate) const DEFAULT_URL: &str = "http://127.0.0.1:9091/transmission/rpc";

/// Name of the configuration file inside the project's configuration directory.
const CONFIG_FILE_NAME: &str = "config.toml";

/// Contents of the TOML configuration file. Every key is optional.
#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct FileConfig {
    /// Transmission RPC URL
    pub(crate) url: Option<String>,
    /// RPC user name
    pub(crate) user: Option<String>,
    /// RPC password
    pub(crate) password: Option<String>,
}

/// Prints `Some("<redacted>")` instead of a secret, so it never ends up in logs.
struct Redacted<'a>(&'a Option<String>);

impl fmt::Debug for Redacted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(_) => f.write_str("Some(\"<redacted>\")"),
            None => f.write_str("None"),
        }
    }
}

impl fmt::Debug for FileConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileConfig")
            .field("url", &self.url)
            .field("user", &self.user)
            .field("password", &Redacted(&self.password))
            .finish()
    }
}

/// RPC user name and password for HTTP basic authentication.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Credentials {
    /// RPC user name
    pub(crate) user: String,
    /// RPC password
    pub(crate) password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("user", &self.user)
            .field("password", &"<redacted>")
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// Transmission RPC URL
    pub(crate) url: String,
    /// Credentials, if a user name or a password is configured
    pub(crate) credentials: Option<Credentials>,
}

/// Returns the first candidate that is set and not empty.
fn first_set<'a>(candidates: impl IntoIterator<Item = Option<&'a str>>) -> Option<&'a str> {
    candidates
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
}

/// Environment variable holding the RPC URL.
pub(crate) const ENV_URL: &str = "TRANSMISSION_RPC_URL";
/// Environment variable holding the RPC user name.
pub(crate) const ENV_USER: &str = "TRANSMISSION_RPC_USER";
/// Environment variable holding the RPC password.
pub(crate) const ENV_PASSWORD: &str = "TRANSMISSION_RPC_PASSWORD";

/// Values read from the environment.
#[derive(Clone, Default)]
pub(crate) struct EnvConfig {
    /// Value of [`ENV_URL`]
    pub(crate) url: Option<String>,
    /// Value of [`ENV_USER`]
    pub(crate) user: Option<String>,
    /// Value of [`ENV_PASSWORD`]
    pub(crate) password: Option<String>,
}

/// Reads [`ENV_URL`], [`ENV_USER`] and [`ENV_PASSWORD`].
///
/// # Errors
///
/// Returns an error if one of the variables is set but not valid Unicode.
pub(crate) fn read_env() -> Result<EnvConfig> {
    fn var(name: &str) -> Result<Option<String>> {
        match std::env::var(name) {
            Ok(value) => Ok(Some(value)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(e @ std::env::VarError::NotUnicode(_)) => Err(Error::EnvVar {
                name: name.to_string(),
                source: e,
            }),
        }
    }
    Ok(EnvConfig {
        url: var(ENV_URL)?,
        user: var(ENV_USER)?,
        password: var(ENV_PASSWORD)?,
    })
}

/// Applies the precedence rules: command line > environment > configuration file > default.
pub(crate) fn resolve(cli_url: Option<&str>, env: &EnvConfig, file: &FileConfig) -> Settings {
    let url = first_set([cli_url, env.url.as_deref(), file.url.as_deref()])
        .unwrap_or(DEFAULT_URL)
        .to_owned();
    let user = first_set([env.user.as_deref(), file.user.as_deref()]);
    let password = first_set([env.password.as_deref(), file.password.as_deref()]);
    let credentials = if user.is_none() && password.is_none() {
        None
    } else {
        Some(Credentials {
            user: user.unwrap_or_default().to_owned(),
            password: password.unwrap_or_default().to_owned(),
        })
    };
    Settings { url, credentials }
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
    let env = read_env()?;
    let file = load()?;
    Ok(resolve(cli_url, &env, &file))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLI_URL: &str = "http://cli:9091/transmission/rpc";
    const FILE_URL: &str = "http://file:9091/transmission/rpc";

    fn file(url: Option<&str>, user: Option<&str>, password: Option<&str>) -> FileConfig {
        FileConfig {
            url: url.map(str::to_owned),
            user: user.map(str::to_owned),
            password: password.map(str::to_owned),
        }
    }

    const ENV_URL_VALUE: &str = "http://env:9091/transmission/rpc";

    fn env(user: Option<&str>, password: Option<&str>) -> EnvConfig {
        EnvConfig {
            url: None,
            user: user.map(str::to_owned),
            password: password.map(str::to_owned),
        }
    }

    fn creds(settings: &Settings) -> Option<(&str, &str)> {
        settings
            .credentials
            .as_ref()
            .map(|c| (c.user.as_str(), c.password.as_str()))
    }

    #[test]
    fn cli_url_wins_over_config_file() {
        let settings = resolve(
            Some(CLI_URL),
            &EnvConfig::default(),
            &file(Some(FILE_URL), None, None),
        );
        assert_eq!(settings.url, CLI_URL);
    }

    #[test]
    fn cli_url_wins_over_environment_and_config_file() {
        let mut environment = env(None, None);
        environment.url = Some(ENV_URL_VALUE.to_owned());
        let settings = resolve(
            Some(CLI_URL),
            &environment,
            &file(Some(FILE_URL), None, None),
        );
        assert_eq!(settings.url, CLI_URL);
    }

    #[test]
    fn environment_url_wins_over_config_file() {
        let mut environment = env(None, None);
        environment.url = Some(ENV_URL_VALUE.to_owned());
        let settings = resolve(None, &environment, &file(Some(FILE_URL), None, None));
        assert_eq!(settings.url, ENV_URL_VALUE);
    }

    #[test]
    fn empty_environment_url_falls_back_to_config_file() {
        let mut environment = env(None, None);
        environment.url = Some(String::new());
        let settings = resolve(Some(""), &environment, &file(Some(FILE_URL), None, None));
        assert_eq!(settings.url, FILE_URL);
        let settings = resolve(None, &environment, &FileConfig::default());
        assert_eq!(settings.url, DEFAULT_URL);
    }

    #[test]
    fn config_file_url_is_used_without_cli_url() {
        let settings = resolve(
            None,
            &EnvConfig::default(),
            &file(Some(FILE_URL), None, None),
        );
        assert_eq!(settings.url, FILE_URL);
    }

    #[test]
    fn default_url_is_used_when_nothing_is_set() {
        let settings = resolve(None, &EnvConfig::default(), &FileConfig::default());
        assert_eq!(settings.url, DEFAULT_URL);
        assert_eq!(settings.credentials, None);
    }

    #[test]
    fn empty_values_are_ignored() {
        let settings = resolve(
            Some(""),
            &EnvConfig::default(),
            &file(Some(FILE_URL), None, None),
        );
        assert_eq!(settings.url, FILE_URL);
        let settings = resolve(
            Some(""),
            &env(Some(""), Some("")),
            &file(Some(""), Some(""), Some("")),
        );
        assert_eq!(settings.url, DEFAULT_URL);
        assert_eq!(settings.credentials, None);
    }

    #[test]
    fn environment_credentials_win_over_config_file() {
        let settings = resolve(
            None,
            &env(Some("env-user"), Some("env-password")),
            &file(None, Some("file-user"), Some("file-password")),
        );
        assert_eq!(creds(&settings), Some(("env-user", "env-password")));
    }

    #[test]
    fn config_file_credentials_are_used_without_environment() {
        let settings = resolve(
            None,
            &EnvConfig::default(),
            &file(None, Some("file-user"), Some("file-password")),
        );
        assert_eq!(creds(&settings), Some(("file-user", "file-password")));
    }

    #[test]
    fn user_and_password_are_resolved_independently() {
        let settings = resolve(
            None,
            &env(Some("env-user"), None),
            &file(None, Some("file-user"), Some("file-password")),
        );
        assert_eq!(creds(&settings), Some(("env-user", "file-password")));

        let settings = resolve(
            None,
            &env(None, Some("env-password")),
            &file(None, Some("file-user"), None),
        );
        assert_eq!(creds(&settings), Some(("file-user", "env-password")));
    }

    #[test]
    fn a_single_credential_leaves_the_other_empty() {
        let settings = resolve(
            None,
            &env(None, Some("env-password")),
            &FileConfig::default(),
        );
        assert_eq!(creds(&settings), Some(("", "env-password")));
    }

    #[test]
    fn debug_output_redacts_passwords() {
        let config = file(None, Some("u"), Some("secret-value"));
        assert!(!format!("{config:?}").contains("secret-value"));
        let settings = resolve(None, &EnvConfig::default(), &config);
        assert!(!format!("{settings:?}").contains("secret-value"));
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
        fs::write(
            &path,
            format!("url = \"{FILE_URL}\"\nuser = \"file-user\"\npassword = \"file-password\"\n"),
        )
        .unwrap();
        let config = load_file_config(&path).unwrap();
        assert_eq!(
            config,
            file(Some(FILE_URL), Some("file-user"), Some("file-password"))
        );

        fs::write(&path, "").unwrap();
        assert_eq!(load_file_config(&path).unwrap(), FileConfig::default());

        fs::write(
            &path, "url = [
",
        )
        .unwrap();
        assert!(matches!(load_file_config(&path), Err(Error::Config { .. })));
        fs::remove_dir_all(&dir).unwrap();
    }
}
