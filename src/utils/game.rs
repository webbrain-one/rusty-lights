use super::bitvec::*;

pub struct Game {
    width: usize,
    height: usize,
    step: usize,
    board: BitVec,
}

pub trait Play {
    fn start(width: usize, height: usize, variant: bool) -> Self;
    fn start_from_file(file_name: &str) -> Self;
    fn tap_normal(&mut self, x: usize, y: usize);
    // fn tap_variant(&mut self, x: usize, y: usize);
    fn print(&self);
    fn get_step(&self) -> usize;
    fn is_win(&self) -> bool;
}

impl Game {
    fn get_index(&self, row: usize, col: usize) -> usize {
        (self.width + 2) * row + col + 1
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
        if !variant {
            // todo!("random tap");
            game.tap_normal(1, 1);
        } else {
        }
        game
    }

    fn start_from_file(file_name: &str) -> Self {
        // example:
        // 2x2
        // #O
        // OO
        Game {
            width: 2,
            height: 2,
            step: 0,
            board: BitVec::new(2),
        }
    }

    fn tap_normal(&mut self, x: usize, y: usize) {
        for i in [(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)] {
            let x = ((x as i32 + 1) + i.0) as usize;
            let y = ((y as i32 + 1) + i.1) as usize;
            self.board.flip(self.get_index(x, y));
        }
        self.step += 1;
    }

    // fn tap_variant(&mut self, x: usize, y: usize) {
    //     todo!();
    // }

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
        assert_eq!(game1.get_index(1, 1), 8);
        assert_eq!(game1.get_index(1, 2), 9);
        assert_eq!(game1.get_index(2, 1), 14);
        assert_eq!(game1.get_index(3, 4), 23);
        let game2 = Game::start(4, 3, true);
        assert_eq!(game2.get_index(1, 1), 8);
        assert_eq!(game2.get_index(1, 2), 9);
        assert_eq!(game2.get_index(2, 1), 14);
        assert_eq!(game2.get_index(3, 4), 23);
    }
}
