#![deny(clippy::unwrap_used)]

mod utils;

use clap::{self, Parser};
use utils::game::*;

#[derive(Parser)]
#[command(version, about)]
#[clap(disable_help_flag = true)]
struct Args {
    /// Start the game from a given file.
    /// If not provided, the program will randomly generate games with a 5x5 board.
    file: Option<String>,
    /// When present, play the variant version of lightsout: a tap will switch lights
    /// on the whole row and the whole column
    #[arg(short, long)]
    variant: bool,
    /// The width of the board.
    /// The width and the height should be both provided at the same time.
    /// This field will be omitted if a specific file is given
    #[arg(short, long)]
    width: Option<usize>,
    /// The height of the board.
    /// The width and the height should be both provided at the same time.
    /// This field will be omitted if a specific file is given
    #[arg(short, long)]
    height: Option<usize>,
    /// Play the TUI version of the game.
    /// Note that this flag only takes effect when a file is given.
    #[arg(short, long)]
    tui: bool,
    /// Print help menu
    #[clap(long, action = clap::ArgAction::HelpLong)]
    help: Option<bool>,
}

fn main() {
    let args = Args::parse();

    match args.file {
        Some(file_name) => {
            let mut game = Game::start_from_file(&file_name);
            if args.tui {
                game.play_tui_game();
            } else {
                game.play_cli_game();
            }
        }
        None => {
            let mut game = match (args.width, args.height) {
                (Some(w), Some(h)) => Game::start(w, h, args.variant),
                (None, None) => Game::start(5, 5, args.variant),
                (_, _) => {
                    eprintln!("Width and height should be given at the same time. ");
                    std::process::exit(1);
                }
            };
            game.play_tui_game();
        }
    }
}
