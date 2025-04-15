use crate::{parse_pair, utils::bitvec::*};
use std::{
    fs,
    iter::{once, repeat},
    path::Path,
    process::exit,
};

pub struct Game {
    width: usize,
    height: usize,
    step: usize,
    board: BitVec,
}

pub trait Play {
    fn start(width: usize, height: usize, variant: bool) -> Self;
    fn start_from_file(file_name: &str) -> Self;
    fn tap_normal(&mut self, row: usize, col: usize);
    fn tap_variant(&mut self, row: usize, col: usize);
    fn print(&self);
    fn get_step(&self) -> usize;
    fn is_win(&self) -> bool;
}

impl Game {
    fn get_index(&self, row: usize, col: usize) -> usize {
        (self.width + 2) * row + col
    }

    fn reset_step(&mut self) {
        self.step = 0;
    }
}

impl Play for Game {
    fn start(width: usize, height: usize, variant: bool) -> Self {
        let board = BitVec::new((width + 2) * (height + 2));
        let mut game = Game {
            width,
            height,
            step: 0,
            board,
        };
        for _ in 0..(width * height / 3) {
            let rand_r = rand::random_range(0..height);
            let rand_c = rand::random_range(0..width);

            if !variant {
                game.tap_normal(rand_r, rand_c);
            } else {
                game.tap_variant(rand_r, rand_c);
            }
        }
        game.reset_step();
        game
    }

    fn start_from_file(file_name: &str) -> Self {
        let board_path = Path::new(file_name);
        let content = fs::read_to_string(board_path).unwrap_or_else(|_| {
            eprintln!(
                "Error while parsing the file: File \"{}\" not found",
                file_name
            );
            exit(1);
        });

        let mut content_it = content.lines();
        let dimension = content_it.next().unwrap();
        let (width, height) = loop {
            match parse_pair(dimension.trim(), "x") {
                Ok((frst, scnd)) => break (frst, scnd),
                Err(_) => {
                    eprintln!("Error while parsing the file: No dimension information");
                    exit(1);
                }
            }
        };

        let board_vec: Vec<bool> = (repeat(false).take(width + 2))
            .chain(
                content_it
                    .map(|s| {
                        once(false)
                            .chain(s.trim().chars().map(|c| {
                                if c == '#' {
                                    true
                                } else if c == 'O' {
                                    false
                                } else {
                                    eprintln!(
                                        "Error while parsing the file: Invalid character {}",
                                        c
                                    );
                                    exit(1);
                                }
                            }))
                            .chain(once(false))
                    })
                    .flatten(),
            )
            .chain(repeat(false).take(width + 2))
            .collect();
        let board = board_vec.into();

        Game {
            width,
            height,
            step: 0,
            board,
        }
    }

    fn tap_normal(&mut self, row: usize, col: usize) {
        for i in [(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)] {
            let r = ((row as i32 + 1) + i.0) as usize;
            let c = ((col as i32 + 1) + i.1) as usize;
            self.board.flip(self.get_index(r, c));
        }
        self.step += 1;
    }

    fn tap_variant(&mut self, row: usize, col: usize) {
        for i in 0..self.width + 1 {
            self.board.flip(self.get_index(row + 1, i));
        }
        for i in 0..self.height + 1 {
            self.board.flip(self.get_index(i, col + 1));
        }
        self.board.flip(self.get_index(row + 1, col + 1));
        self.step += 1;
    }

    fn print(&self) {
        let mut buffer: String = String::new();

        for r in 1..=self.height {
            for c in 1..=self.width {
                if self.board.get(self.get_index(r, c)) {
                    buffer.push('●');
                    buffer.push(' ');
                } else {
                    buffer.push('○');
                    buffer.push(' ');
                }
            }
            buffer.pop();
            buffer.push('\n');
        }
        buffer.pop();

        println!("{}", buffer);
    }

    fn get_step(&self) -> usize {
        self.step
    }

    fn is_win(&self) -> bool {
        for r in 1..=self.height {
            for c in 1..=self.width {
                if self.board.get(self.get_index(r, c)) {
                    return false;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_index_test() {
        let game1 = Game::start(4, 3, false);
        assert_eq!(game1.get_index(1, 1), 7);
        assert_eq!(game1.get_index(1, 2), 8);
        assert_eq!(game1.get_index(2, 1), 13);
        assert_eq!(game1.get_index(3, 4), 22);
        let game2 = Game::start(4, 3, true);
        assert_eq!(game2.get_index(1, 1), 7);
        assert_eq!(game2.get_index(1, 2), 8);
        assert_eq!(game2.get_index(2, 1), 13);
        assert_eq!(game2.get_index(3, 4), 22);
    }
}
