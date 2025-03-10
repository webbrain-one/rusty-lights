mod utils;

use clap::{self, Parser};
use utils::game::*;

#[derive(Parser)]
struct Args {
    file: Option<String>,
    #[arg(long)]
    variant: bool,
}

fn main() {
    let args = Args::parse();

    let mut game = match args.file {
        Some(file_name) => Game::start_from_file(&file_name),
        None => {
            println!("Enter the dimension of the board, eg: \"6x8\":");
            let width;
            let height;
            loop {
                let mut pair = String::new();
                std::io::stdin()
                    .read_line(&mut pair)
                    .expect("Failed to read input");
                let pair = pair.trim();
                if let Some((x_str, y_str)) = pair.split_once("x") {
                    let x_num = x_str.trim().parse();
                    let y_num = y_str.trim().parse();
                    if x_num.is_ok() && y_num.is_ok() {
                        width = x_num.unwrap();
                        height = y_num.unwrap();
                        break;
                    }
                }
                println!("Wrong format, please re-enter:");
            }
            Game::start(width, height, args.variant)
        }
    };
    println!(
        "Try your best to get all the lights out!!!
Now enter the coordinate you want to tap in \"x:y\" form:"
    );
    game.print();

    while !game.is_win() {
        let x;
        let y;
        loop {
            let mut pair = String::new();
            std::io::stdin()
                .read_line(&mut pair)
                .expect("Failed to read input");
            let pair = pair.trim();
            if let Some((x_str, y_str)) = pair.split_once(":") {
                let x_num = x_str.trim().parse();
                let y_num = y_str.trim().parse();
                if x_num.is_ok() && y_num.is_ok() {
                    x = x_num.unwrap();
                    y = y_num.unwrap();
                    break;
                }
            }
            println!("out of bound, please reenter");
        }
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
