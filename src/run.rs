use crate::{
    cli::{Cli, Command, GenerateCommand},
    print_last_active_torrent_details, Result,
};
use clap::{CommandFactory, Parser};
use clap_complete::{generate as generate_completions, shells, Generator};
use clap_complete_nushell::Nushell;
use std::io;
use tracing::instrument;

/// Parses the CLI commands and makes the required API calls to execute them.
#[instrument]
pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    match &cli.command {
        Command::LastActivity => {
            print_last_active_torrent_details(cli.url.as_deref()).await?;
        }

        Command::Generate(generate) => {
            let mut cmd = Cli::command();
            match generate {
                GenerateCommand::Bash => print_completions(shells::Bash, &mut cmd),
                GenerateCommand::Elvish => print_completions(shells::Elvish, &mut cmd),
                GenerateCommand::Fish => print_completions(shells::Fish, &mut cmd),
                GenerateCommand::Nushell => print_completions(Nushell, &mut cmd),
                GenerateCommand::PowerShell => print_completions(shells::PowerShell, &mut cmd),
                GenerateCommand::Zsh => print_completions(shells::Zsh, &mut cmd),
            }
        }
    };
    Ok(())
}

fn print_completions<G: Generator>(generator: G, cmd: &mut clap::Command) {
    generate_completions(
        generator,
        cmd,
        cmd.get_name().to_string(),
        &mut io::stdout(),
    );
}
