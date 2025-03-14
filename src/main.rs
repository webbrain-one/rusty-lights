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
}

#[derive(Debug)]
pub enum ParseError {
    InvalidFormat,
    ParseIntError(ParseIntError),
}

pub fn parse_pair(str: &str, delimiter: &str) -> Result<(usize, usize), ParseError> {
    let (x_str, y_str) = str.split_once(delimiter).ok_or(ParseError::InvalidFormat)?;

    let x_num = x_str
        .trim()
        .parse::<usize>()
        .map_err(ParseError::ParseIntError)?;
    let y_num = y_str
        .trim()
        .parse::<usize>()
        .map_err(ParseError::ParseIntError)?;

    Ok((x_num, y_num))
}
fn main() {
    let args = Args::parse();

    let mut game = match args.file {
        Some(file_name) => Game::start_from_file(&file_name),
        None => {
            println!("Enter the width and the height of the board, eg: \"6x8\":");
            std::io::stdout().flush().unwrap();
            let (width, height) = loop {
                let mut pair = String::new();
                if std::io::stdin().read_line(&mut pair).is_err() {
                    println!("Failed to read input. Please try again:");
                    continue;
                }
                match parse_pair(pair.trim(), "x") {
                    Ok((frst, scnd)) => break (frst, scnd),
                    Err(_) => println!("Wrong format, please re-enter:"),
                }
            };
            Game::start(width, height, args.variant)
        }
    };
    println!(
        "Try your best to get all the lights out!!!
Now enter the coordinate you want to tap in \"row:column\" form:"
    );
    std::io::stdout().flush().unwrap();
    game.print();

    while !game.is_win() {
        let (x, y) = loop {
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
        println!("Flipping {x}:{y}");
        if !args.variant {
            game.tap_normal(x, y);
        } else {
            todo!("tap variant");
            // game.tap_variant(x, y);
        }
        game.print();
    }

    println!(
        "You used {} steps to get all the lights out!",
        game.get_step()
    );
}
