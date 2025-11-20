mod utils;

use clap::{self, Parser};
use utils::game::*;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Start the game from a given file. If not provided, the program
    /// will randomly generate a game after asking for a dimension.
    file: Option<String>,
    /// When present, play the variant version of lightsout: a tap will switch lights
    /// on the whole row and the whole column
    #[arg(long)]
    variant: bool,
    /// The width of the board.
    /// The width and the height should be both given, or this program exits with code 1.
    /// This field will be omitted if a specific file is given
    #[arg(long)]
    width: Option<usize>,
    /// The height of the board.
    /// The width and the height should be both given, or this program exits with code 1.
    /// This field will be omitted if a specific file is given
    #[arg(long)]
    height: Option<usize>,
    #[arg(long)]
    tui: bool,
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
            if args.width.is_some() ^ args.height.is_some() {
                eprintln!("Width and height should be given at the same time. ");
                std::process::exit(1);
            }
            let mut game = if args.width.is_none() || args.height.is_none() {
                Game::start(5, 5, args.variant)
            } else {
                Game::start(args.width.unwrap(), args.height.unwrap(), args.variant)
            };
            game.play_tui_game();
        }
    }
}
