use crate::{
    cli::{Cli, Command, GenerateCommand},
    print_last_active_torrent_details, Result,
};
use clap::{Command as ClapCommand, CommandFactory, Parser};
use clap_complete::{generate as generate_completions, shells, Generator};
use clap_complete_nushell::Nushell;
use std::io;
use tracing::instrument;

/// Parses the CLI commands and makes the required API calls to execute them.
#[instrument]
pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    match &cli.command {
        Command::LastActivity(_) => {
            println!("last activity");
            print_last_active_torrent_details().await?;
        }

        Command::Generate(generate) => {
            let mut cmd = Cli::command();
            match generate {
                GenerateCommand::Bash(_) => {
                    print_completions(shells::Bash, &mut cmd);
                }
                GenerateCommand::Elvish(_) => {
                    print_completions(shells::Elvish, &mut cmd);
                }
                GenerateCommand::Fish(_) => {
                    print_completions(shells::Fish, &mut cmd);
                }
                GenerateCommand::Nushell(_) => {
                    print_completions(Nushell, &mut cmd);
                }
                GenerateCommand::PowerShell(_) => {
                    print_completions(shells::PowerShell, &mut cmd);
                }
                GenerateCommand::Zsh(_) => {
                    print_completions(shells::Zsh, &mut cmd);
                }
            }
        }
    };
    Ok(())
}

fn print_completions<G: Generator>(generator: G, cmd: &mut ClapCommand) {
    generate_completions(
        generator,
        cmd,
        cmd.get_name().to_string(),
        &mut io::stdout(),
    );
}
