//! CLI for Transmission RPC

#[cfg(test)]
use clap::CommandFactory;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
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
