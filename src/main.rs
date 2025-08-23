mod utils;

use clap::{self, Parser};
use std::{io::Write, num::ParseIntError};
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
}

#[derive(Debug)]
pub enum ParseError {
    InvalidFormat,
    ParseIntError(ParseIntError),
}

pub fn parse_pair(str: &str, delimiter: &str) -> Result<(usize, usize), ParseError> {
    let (frst, scnd) = str.split_once(delimiter).ok_or(ParseError::InvalidFormat)?;

    let frst_num = frst
        .trim()
        .parse::<usize>()
        .map_err(ParseError::ParseIntError)?;
    let scnd_num = scnd
        .trim()
        .parse::<usize>()
        .map_err(ParseError::ParseIntError)?;

    Ok((frst_num, scnd_num))
}

fn main() {
    let args = Args::parse();

    let mut game = match args.file {
        Some(file_name) => Game::start_from_file(&file_name),
        None => {
            if args.width.is_some() ^ args.height.is_some() {
                eprintln!("Width and height should be given at the same time. ");
                std::process::exit(1);
            }
            if !args.width.is_some() || !args.height.is_some() {
                Game::start(3, 3, args.variant)
            } else {
                Game::start(args.width.unwrap(), args.height.unwrap(), args.variant)
            }
        }
    };
    println!(
        "Try your best to get all the lights out!!!
Now enter the coordinate you want to tap in \"row:column\" form:"
    );
    std::io::stdout().flush().unwrap();
    game.print();

    while !game.is_win() {
        let (row, col) = loop {
            let mut pair = String::new();
            if std::io::stdin().read_line(&mut pair).is_err() {
                println!("Failed to read input. Please try again:");
                std::io::stdout().flush().unwrap();
                continue;
            }
            match parse_pair(pair.trim(), ":") {
                Ok((frst, scnd)) => break (frst, scnd),
                Err(_) => println!("Wrong format, please re-enter:"),
            }
        };
        println!("Flipping {row}:{col}");
        if !args.variant {
            game.tap_normal(row, col);
        } else {
            game.tap_variant(row, col);
        }
        game.print();
    }

    println!(
        "You used {} steps to get all the lights out!",
        game.get_step()
    );
}
