mod branch;
mod fetch;
mod git;
mod log;
mod ui;

use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "gud", about = "Interactive git helper", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Don't fetch from remotes in the background (or set `git config gud.autoFetch false`)
    #[arg(long, global = true)]
    no_fetch: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Interactively switch to or delete local branches
    #[command(visible_aliases = ["b", "switch"])]
    Branch,
    /// Browse commits; soft/hard reset to one or edit its message
    #[command(visible_alias = "l")]
    Log,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // Plain `gud` shows help and succeeds: winget's validation runs the
    // executable without arguments and rejects a non-zero exit.
    let Some(command) = cli.command else {
        Cli::command().print_help()?;
        return Ok(());
    };
    let code = match command {
        Command::Branch => branch::run(!cli.no_fetch)?,
        Command::Log => log::run(!cli.no_fetch)?,
    };
    std::process::exit(code);
}
