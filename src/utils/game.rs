use crate::{
    parse_pair,
    utils::{bitvec::*, linalg::f2_gauss},
};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, BorderType, Padding, Paragraph},
};
use std::{collections::HashSet, fs, io::Write, iter::repeat, path::Path, process::exit};

pub struct Game {
    width: usize,
    height: usize,
    step: usize,
    board: BitVec,
    variant: bool,
    solution_board: SolutionBoardStatus,
}

enum SolutionBoardStatus {
    NotYetCalculated,
    SomeSolution(BitVec),
    NoSolution,
}

pub trait Play {
    fn start(width: usize, height: usize, variant: bool) -> Self;
    fn start_from_file(file_name: &str) -> Self;
    fn tap(&mut self, row: usize, col: usize);
    fn draw_board(&self, curr_r: usize, curr_c: usize) -> Vec<Line>;
    fn print(&self);
    fn get_step(&self) -> usize;
    fn is_win(&self) -> bool;
    fn play_cli_game(&mut self);
    fn play_tui_game(&mut self);
    fn toggle_solution(&mut self);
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
            variant,
            solution_board: SolutionBoardStatus::NotYetCalculated,
        };
        for _ in 0..(width * height / 3) {
            let rand_r = rand::random_range(0..height);
            let rand_c = rand::random_range(0..width);
            game.tap(rand_r, rand_c);
        }
        game.reset_step();
        game
    }

    fn start_from_file(file_name: &str) -> Self {
        let board_path = Path::new(file_name);
        let content = fs::read_to_string(board_path)
            .unwrap_or_else(|_| {
                eprintln!(
                    "Error while parsing the file: File \"{}\" not found",
                    file_name
                );
                exit(1);
            })
            .trim()
            .to_string();

        let mut content_it = content.lines();
        let dimension_line = content_it.next().unwrap_or_else(|| {
            eprintln!("Error while parsing the file: No dimension information");
            exit(1);
        });
        let mut dimension_parts = dimension_line.split_whitespace();
        let (width, height) = match dimension_parts.next() {
            Some(dimension) => match parse_pair(dimension.trim(), "x") {
                Ok((frst, scnd)) => (frst, scnd),
                Err(_) => {
                    eprintln!(
                        "Error while parsing the file: Wrong dimension format \"{}\"",
                        dimension
                    );
                    exit(1);
                }
            },
            None => {
                eprintln!("Error while parsing the file: No dimension information");
                exit(1);
            }
        };
        let variant = match dimension_parts.next() {
            Some(flag) if flag == "var" => true,
            Some(flag) => {
                eprintln!(
                    "Error while parsing the file: Unexpected token \"{}\" after dimension",
                    flag
                );
                exit(1);
            }
            None => false,
        };

        let mut board_vec: Vec<bool> = Vec::with_capacity((width + 2) * (height + 2));
        board_vec.extend(repeat(false).take(width + 2));
        let mut height_count = 0;
        for (r_idx, line) in content_it.enumerate() {
            height_count += 1;
            if r_idx + 1 > height {
                eprint!("Error while parsing the file: More rows than expected");
                eprintln!(" ({} rows expected, found more)", height);
                exit(1);
            }

            board_vec.push(false);
            let mut width_count = 0;
            for (c_idx, c) in line.trim().chars().enumerate() {
                width_count += 1;
                if c_idx + 1 > width {
                    eprint!(
                        "Error while parsing the file: More columns than expected at row {}",
                        r_idx + 1
                    );
                    eprintln!(" ({} columns expected, found more)", width);
                    exit(1);
                }

                match c {
                    '#' => board_vec.push(true),
                    'O' => board_vec.push(false),
                    _ => {
                        eprint!("Error while parsing the file: Invalid character \"{}\"", c);
                        eprintln!(" found at row {} column {}", r_idx + 1, c_idx + 1);
                        exit(1);
                    }
                }
            }
            if width_count != width {
                eprint!(
                    "Error while parsing the file: Less columns than expected at row {}",
                    r_idx + 1
                );
                eprintln!(" ({} columns expected, found only {})", width, width_count);
                exit(1);
            }
            board_vec.push(false);
        }
        if height_count != height {
            eprint!("Error while parsing the file: Less rows than expected");
            eprintln!(" ({} rows expected, found only {})", height, height_count);
            exit(1);
        }
        board_vec.extend(repeat(false).take(width + 2));
        let board = board_vec.into();

        Game {
            width,
            height,
            step: 0,
            board,
            variant,
            solution_board: SolutionBoardStatus::NotYetCalculated,
        }
    }

    fn tap(&mut self, row: usize, col: usize) {
        match self.variant {
            false => {
                for i in [(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)] {
                    let r = ((row as i32 + 1) + i.0) as usize;
                    let c = ((col as i32 + 1) + i.1) as usize;
                    self.board.flip(self.get_index(r, c));
                }
            }
            true => {
                for i in 0..self.width + 1 {
                    self.board.flip(self.get_index(row + 1, i));
                }
                for i in 0..self.height + 1 {
                    self.board.flip(self.get_index(i, col + 1));
                }
                self.board.flip(self.get_index(row + 1, col + 1));
            }
        }
        let idx = self.get_index(row + 1, col + 1);
        if let SolutionBoardStatus::SomeSolution(sol) = &mut self.solution_board {
            sol.flip(idx);
        }
        self.step += 1;
    }

    fn draw_board(&self, curr_r: usize, curr_c: usize) -> Vec<Line> {
        let mut buffer = vec![];
        for r in 1..=self.height {
            let mut row = vec![];
            for c in 1..=self.width {
                let char = match self.board.get(self.get_index(r, c)) {
                    true => match curr_r == r - 1 && curr_c == c - 1 {
                        true => "■",
                        false => "●",
                    },
                    false => match curr_r == r - 1 && curr_c == c - 1 {
                        true => "□",
                        false => "○",
                    },
                };

                let span = match &self.solution_board {
                    SolutionBoardStatus::NotYetCalculated => Span::from(char),
                    SolutionBoardStatus::SomeSolution(sol) => match sol.get(self.get_index(r, c)) {
                        true => Span::styled(char, Style::default().fg(Color::LightMagenta)),
                        false => Span::from(char),
                    },
                    SolutionBoardStatus::NoSolution => {
                        Span::styled(char, Style::default().fg(Color::LightRed))
                    }
                };
                row.push(span);
                row.push(Span::from(" "));
            }
            row.pop();
            buffer.push(row.into());
        }

        buffer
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

    fn play_cli_game(&mut self) {
        println!(
            "Try your best to get all the lights out!!! \nNow enter the coordinate you want to tap in \"row:column\" form:"
        );
        std::io::stdout().flush().unwrap();
        self.print();

        while !self.is_win() {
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
            self.tap(row, col);
            self.print();
        }

        println!(
            "You used {} steps to get all the lights out!",
            self.get_step()
        );
    }

    fn play_tui_game(&mut self) {
        let mut terminal = ratatui::init();
        let (mut curr_c, mut curr_r) = (0, 0);
        while !self.is_win() {
            terminal
                .draw(|frame| {
                    let info_block = Block::bordered()
                        .border_type(BorderType::Double)
                        .title_alignment(Alignment::Center)
                        .title_bottom(" ↓/j ")
                        .title_bottom(" ↑/k ")
                        .title_bottom(" tap: <space> ")
                        .title_bottom(" ←/h ")
                        .title_bottom(" →/l ");
                    let board_block = Paragraph::new(self.draw_board(curr_r, curr_c)).block(
                        Block::bordered()
                            .border_type(BorderType::Rounded)
                            .padding(Padding::horizontal(1)),
                    );

                    let info_area = frame.area();
                    let board_area = info_block.inner(info_area);
                    let [board_area] =
                        Layout::vertical([Constraint::Length(self.height as u16 + 2)])
                            .flex(Flex::Center)
                            .areas(board_area);
                    let [board_area] =
                        Layout::horizontal([Constraint::Length(self.width as u16 * 2 + 3)])
                            .flex(Flex::Center)
                            .areas(board_area);

                    frame.render_widget(info_block, info_area);
                    frame.render_widget(board_block, board_area);
                })
                .expect("failed to draw frame");
            match event::read().expect("msg") {
                Event::Key(key_event) => match key_event.code {
                    KeyCode::Char('h') | KeyCode::Left => {
                        curr_c = (curr_c + self.width - 1) % self.width;
                    }
                    KeyCode::Char('j') | KeyCode::Down => curr_r = (curr_r + 1) % self.height,
                    KeyCode::Char('k') | KeyCode::Up => {
                        curr_r = (curr_r + self.height - 1) % self.height;
                    }
                    KeyCode::Char('l') | KeyCode::Right => curr_c = (curr_c + 1) % self.width,
                    KeyCode::Char(' ') => self.tap(curr_r, curr_c),
                    KeyCode::Char('s') => self.toggle_solution(),
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                _ => {}
            }
        }
        loop {
            if !self.is_win() {
                break;
            }
            terminal
                .draw(|frame| {
                    let info_block = Block::bordered()
                        .border_type(BorderType::Double)
                        .title_alignment(Alignment::Center)
                        .title_bottom(" ↓/j ")
                        .title_bottom(" ↑/k ")
                        .title_bottom(" tap: <space> ")
                        .title_bottom(" ←/h ")
                        .title_bottom(" →/l ");
                    let win_text = format!(
                        "You won within {} steps!\nType `q` to exit.",
                        self.get_step()
                    );
                    let board_block = Paragraph::new(win_text.clone());
                    let info_area = frame.area();
                    let board_area = info_block.inner(info_area);
                    let [board_area] = Layout::vertical([Constraint::Length(2)])
                        .flex(Flex::Center)
                        .areas(board_area);
                    let [board_area] =
                        Layout::horizontal([Constraint::Length(win_text.len() as u16)])
                            .flex(Flex::Center)
                            .areas(board_area);

                    frame.render_widget(info_block, info_area);
                    frame.render_widget(board_block, board_area);
                })
                .expect("failed to draw frame");
            match event::read().expect("msg") {
                Event::Key(key_event) => match key_event.code {
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                _ => {}
            }
        }
        ratatui::restore();
        if self.is_win() {
            println!(
                "You used {} steps to get all the lights out!",
                self.get_step()
            );
        }
    }

    fn toggle_solution(&mut self) {
        self.solution_board = match self.solution_board {
            SolutionBoardStatus::NotYetCalculated => {
                let mut solution_board = BitVec::new((self.width + 2) * (self.height + 2));

                let mut augmented_rows: Vec<HashSet<usize>> =
                    Vec::with_capacity(self.width * self.height);
                for r in 0..self.height {
                    for c in 0..self.width {
                        // TODO: optimize
                        let mut grid: HashSet<usize> = HashSet::new();
                        if self.board.get(self.get_index(1 + r, 1 + c)) {
                            grid.insert(self.width * self.height);
                        }
                        if !self.variant {
                            for i in [(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)] {
                                let (r, c) = (r as i32 + i.0, c as i32 + i.1);
                                if r < 0 || c < 0 {
                                    continue;
                                }
                                let (r, c) = (r as usize, c as usize);
                                if r >= self.height || c >= self.width {
                                    continue;
                                }

                                grid.insert(r * self.width + c);
                            }
                        } else {
                            todo!()
                        }

                        augmented_rows.push(grid);
                    }
                }

                if !f2_gauss(&mut augmented_rows) {
                    SolutionBoardStatus::NoSolution
                } else {
                    for (i, r) in augmented_rows.iter().enumerate() {
                        if r.contains(&(self.width * self.height)) {
                            solution_board
                                .flip(self.get_index(1 + i / self.width, 1 + i % self.width));
                        }
                    }
                    SolutionBoardStatus::SomeSolution(solution_board)
                }
            }
            SolutionBoardStatus::SomeSolution(_) => SolutionBoardStatus::NotYetCalculated,
            SolutionBoardStatus::NoSolution => SolutionBoardStatus::NotYetCalculated,
        };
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
