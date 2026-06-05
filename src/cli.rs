//! CLI for Transmission RPC

#[cfg(test)]
use clap::CommandFactory;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Info about last activity
    LastActivity(LastActivityArgs),
    /// Generate command completions
    #[command(subcommand)]
    Generate(GenerateCommand),
}

#[derive(Args)]
pub(crate) struct LastActivityArgs;

#[derive(Subcommand)]
pub(crate) enum GenerateCommand {
    /// generate completion file for Bash
    Bash(GenerateBashArgs),
    /// generate completion file for Elvish
    Elvish(GenerateElvishArgs),
    /// generate completion file for Fish
    Fish(GenerateFishArgs),
    /// generate completion file for Nushell
    Nushell(GenerateNushellArgs),
    /// generate completion file for PowerShell
    PowerShell(GeneratePowerShellArgs),
    /// generate completion file for Zsh
    Zsh(GenerateZshArgs),
}

#[derive(Args)]
pub(crate) struct GenerateBashArgs;

#[derive(Args)]
pub(crate) struct GenerateElvishArgs;

#[derive(Args)]
pub(crate) struct GenerateFishArgs;

#[derive(Args)]
pub(crate) struct GenerateNushellArgs;

#[derive(Args)]
pub(crate) struct GeneratePowerShellArgs;

#[derive(Args)]
pub(crate) struct GenerateZshArgs;

#[test]
fn verify_cli() {
    Cli::command().debug_assert();
}
