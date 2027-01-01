//! Developer tools for inspecting WOLF RPG game data.

mod commands;
mod dump;
mod strings;

use std::io::Write;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use wolf_text::Encoding;

/// Inspect WOLF RPG Editor game data.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print a data file as JSON (supported so far: .mps maps, database .project/.dat,
    /// CommonEvent.dat, MapTree.dat, MapTreeOpenStatus.dat, TileSetData.dat).
    Dump {
        /// Path to the data file.
        file: PathBuf,
        /// Text encoding of the game.
        #[arg(long, value_enum, default_value_t = EncodingArg::Sjis)]
        encoding: EncodingArg,
        /// Include tile layers (width x height x 3 numbers per map).
        #[arg(long)]
        tiles: bool,
    },
    /// Histogram of event command codes used by a game's maps and common events.
    Commands {
        /// Path to the game folder (the folder containing `Data`, or `Data` itself).
        game_dir: PathBuf,
        /// Print JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
}

/// Text encoding, by editor edition.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum EncodingArg {
    /// Shift-JIS / CP932 (Japanese editor).
    Sjis,
    /// CP949 (Korean editor).
    Cp949,
    /// Windows-1252 (English editor).
    Cp1252,
    /// UTF-8.
    Utf8,
}

impl From<EncodingArg> for Encoding {
    fn from(e: EncodingArg) -> Self {
        match e {
            EncodingArg::Sjis => Encoding::ShiftJis,
            EncodingArg::Cp949 => Encoding::Cp949,
            EncodingArg::Cp1252 => Encoding::Windows1252,
            EncodingArg::Utf8 => Encoding::Utf8,
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    let mut out = std::io::stdout().lock();
    match cli.command {
        Command::Dump {
            file,
            encoding,
            tiles,
        } => {
            let value = dump::dump_file(&file, encoding.into(), tiles)?;
            serde_json::to_writer_pretty(&mut out, &value)?;
            writeln!(out)?;
        }
        Command::Commands { game_dir, json } => {
            let report = commands::scan_game(&game_dir)?;
            if json {
                serde_json::to_writer_pretty(&mut out, &report.to_json())?;
                writeln!(out)?;
            } else {
                report.write_table(&mut out)?;
            }
            if !report.failures.is_empty() {
                anyhow::bail!("{} file(s) failed to parse", report.failures.len());
            }
        }
    }
    Ok(())
}
