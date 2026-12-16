//! CLI for Transmission RPC

#[cfg(test)]
use clap::CommandFactory;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    /// Transmission RPC URL (overrides the `url` key of the configuration
    /// file; default: http://127.0.0.1:9091/transmission/rpc). RPC credentials are
    /// read from TRANSMISSION_RPC_USER and TRANSMISSION_RPC_PASSWORD, or else
    /// from the `user` and `password` keys of the configuration file
    #[arg(
        short = 'U',
        long,
        global = true,
        value_name = "URL",
        env = "TRANSMISSION_RPC_URL"
    )]
    pub(crate) url: Option<String>,

    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Info about last activity
    LastActivity,
    /// Generate command completions
    #[command(subcommand)]
    Generate(GenerateCommand),
}

#[derive(Subcommand)]
pub(crate) enum GenerateCommand {
    /// Generate a completion file for Bash
    Bash,
    /// Generate a completion file for Elvish
    Elvish,
    /// Generate a completion file for Fish
    Fish,
    /// Generate a completion file for Nushell
    Nushell,
    /// Generate a completion file for PowerShell
    PowerShell,
    /// Generate a completion file for Zsh
    Zsh,
}

#[test]
fn verify_cli() {
    Cli::command().debug_assert();
}
