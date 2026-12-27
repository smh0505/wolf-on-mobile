//! Developer tools for inspecting WOLF RPG game data.

use clap::{Parser, Subcommand};

/// Inspect WOLF RPG Editor game data.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print a data file as JSON.
    Dump {
        /// Path to the data file.
        file: std::path::PathBuf,
    },
    /// Histogram of event command codes used by a game.
    Commands {
        /// Path to the game folder.
        game_dir: std::path::PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    match cli.command {
        Command::Dump { file } => anyhow::bail!("dump not implemented yet: {}", file.display()),
        Command::Commands { game_dir } => {
            anyhow::bail!("commands not implemented yet: {}", game_dir.display())
        }
    }
}
