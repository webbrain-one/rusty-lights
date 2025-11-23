use crate::utils::{bitvec::*, linalg::f2_gauss};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, BorderType, Padding, Paragraph},
};
use std::{
    collections::HashSet, fs, io::Write, iter::repeat, num::ParseIntError, path::Path,
    process::exit,
};

pub struct Game {
    width: usize,
    height: usize,
    step: usize,
    board: BitVec,
    variant: bool,
    is_solver_enable: bool,
    solution_board: SolutionBoardStatus,
}

#[derive(Clone, Copy)]
struct CursorPosition {
    row: usize,
    col: usize,
}

impl CursorPosition {
    fn origin() -> Self {
        Self { row: 0, col: 0 }
    }
}

enum SolutionBoardStatus {
    NotYetCalculated,
    SomeSolution(BitVec),
    NoSolution,
}

enum TuiScreen {
    Playing,
    Won,
}

#[derive(Debug)]
enum ParseError {
    InvalidFormat,
    ParseIntError(ParseIntError),
}

pub trait Play {
    fn start(width: usize, height: usize, variant: bool, is_solver_enable: bool) -> Self;
    fn start_from_file(file_name: &str, is_solver_enable: bool) -> Self;
    fn tap(&mut self, row: usize, col: usize);
    fn draw_board(&self, curr_r: usize, curr_c: usize) -> Vec<Line<'_>>;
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

    fn parse_pair(str: &str, delimiter: &str) -> Result<(usize, usize), ParseError> {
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

    fn border_block(with_shortcuts: bool) -> Block<'static> {
        let mut base_block = Block::bordered().border_type(BorderType::Double);
        if with_shortcuts {
            base_block = base_block
                .title_alignment(Alignment::Center)
                .title_bottom(" ←/h ")
                .title_bottom(" ↓/j ")
                .title_bottom(" tap: <space> ")
                .title_bottom(" ↑/k ")
                .title_bottom(" →/l ")
        }
        base_block
    }

    fn centered_area(area: Rect, height: u16, width: u16) -> Rect {
        let [vertical] = Layout::vertical([Constraint::Length(height.max(1))])
            .flex(Flex::Center)
            .areas(area);
        let [horizontal] = Layout::horizontal([Constraint::Length(width.max(1))])
            .flex(Flex::Center)
            .areas(vertical);
        horizontal
    }

    fn shortcuts_paragraph(is_solver_enable: bool) -> Paragraph<'static> {
        Paragraph::new(vec![
            Line::from("q: quit"),
            Line::from({
                if is_solver_enable {
                    "s: toggle solution"
                } else {
                    ""
                }
            }),
        ])
        .alignment(Alignment::Center)
    }

    fn draw_play_screen(&self, frame: &mut Frame, cursor: CursorPosition) {
        let info_block = Self::border_block(true);
        let info_area = frame.area();
        let inner_area = info_block.inner(info_area);
        let board_block = Paragraph::new(self.draw_board(cursor.row, cursor.col)).block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .padding(Padding::horizontal(1)),
        );
        let shortcuts_area = Rect {
            x: inner_area.x,
            y: inner_area.y + inner_area.height - 2,
            width: inner_area.width,
            height: 2,
        };
        let board_area = Self::centered_area(
            inner_area,
            self.height as u16 + 2,
            self.width as u16 * 2 + 3,
        );

        frame.render_widget(info_block, info_area);
        frame.render_widget(board_block, board_area);
        frame.render_widget(
            Self::shortcuts_paragraph(self.is_solver_enable),
            shortcuts_area,
        );
    }

    fn draw_win_screen(&self, frame: &mut Frame) {
        let info_block = Self::border_block(false);
        let win_text = format!("You won within {} steps!", self.get_step());
        let win_text_paragraph = Paragraph::new(vec![
            Line::from(win_text.clone()),
            Line::from("Type q to exit"),
        ])
        .alignment(Alignment::Center);
        let info_area = frame.area();
        let inner_area = info_block.inner(info_area);
        let board_area = Self::centered_area(inner_area, 2, win_text.len() as u16);

        frame.render_widget(info_block, info_area);
        frame.render_widget(win_text_paragraph, board_area);
    }

    fn handle_play_key(&mut self, code: KeyCode, cursor: &mut CursorPosition) -> bool {
        match code {
            KeyCode::Char('h') | KeyCode::Left => {
                cursor.col = (cursor.col + self.width - 1) % self.width;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                cursor.row = (cursor.row + 1) % self.height;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                cursor.row = (cursor.row + self.height - 1) % self.height;
            }
            KeyCode::Char('l') | KeyCode::Right => {
                cursor.col = (cursor.col + 1) % self.width;
            }
            KeyCode::Char(' ') => self.tap(cursor.row, cursor.col),
            KeyCode::Char('s') => {
                if self.is_solver_enable {
                    self.toggle_solution()
                }
            }
            KeyCode::Char('q') => return true,
            _ => {}
        }
        false
    }
}

impl Play for Game {
    fn start(width: usize, height: usize, variant: bool, is_solver_enable: bool) -> Self {
        let board = BitVec::new((width + 2) * (height + 2));
        let mut game = Game {
            width,
            height,
            step: 0,
            board,
            variant,
            is_solver_enable,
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

    fn start_from_file(file_name: &str, is_solver_enable: bool) -> Self {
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
            Some(dimension) => match Self::parse_pair(dimension.trim(), "x") {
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
            Some("var") => true,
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
            is_solver_enable,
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

    fn draw_board(&self, curr_r: usize, curr_c: usize) -> Vec<Line<'_>> {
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
        println!("Try your best to get all the lights out!!!");
        println!("Now enter the 0-indexed coordinate you want to tap in \"row:column\" form:");
        std::io::stdout().flush().unwrap_or_else(|_| todo!());
        self.print();

        while !self.is_win() {
            let (row, col) = loop {
                let mut pair = String::new();
                if std::io::stdin().read_line(&mut pair).is_err() {
                    println!("Failed to read input. Please try again:");
                    std::io::stdout().flush().unwrap_or_else(|_| todo!());
                    continue;
                }
                if pair.trim().is_empty() {
                    eprintln!("Unexpected end of input!");
                    exit(1);
                }
                match Self::parse_pair(pair.trim(), ":") {
                    Ok((frst, scnd)) => break (frst, scnd),
                    Err(_) => println!("Wrong format, please re-enter:"),
                }
            };
            if row >= self.height {
                eprintln!("Invalid row '{}' (expected a value < {})", row, self.height);
                exit(1);
            }
            if col >= self.width {
                eprintln!(
                    "Invalid column '{}' (expected a value < {})",
                    col, self.width
                );
                exit(1);
            }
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
        let mut cursor = CursorPosition::origin();
        let mut screen = TuiScreen::Playing;
        let mut running = true;
        while running {
            terminal
                .draw(|frame| match screen {
                    TuiScreen::Playing => self.draw_play_screen(frame, cursor),
                    TuiScreen::Won => self.draw_win_screen(frame),
                })
                .expect("failed to draw frame");

            if let Event::Key(key_event) = event::read().expect("msg") {
                match screen {
                    TuiScreen::Playing => {
                        if self.handle_play_key(key_event.code, &mut cursor) {
                            running = false;
                        } else if self.is_win() {
                            screen = TuiScreen::Won;
                        }
                    }
                    TuiScreen::Won => {
                        if let KeyCode::Char('q') = key_event.code {
                            running = false;
                        }
                    }
                }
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
                        // TODO: optimize (dont need to recompute matrix)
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
                            for i in 0..self.width {
                                grid.insert(r * self.width + i);
                            }
                            for i in 0..self.height {
                                grid.insert(i * self.width + c);
                            }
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
        let game1 = Game::start(4, 3, false, false);
        assert_eq!(game1.get_index(1, 1), 7);
        assert_eq!(game1.get_index(1, 2), 8);
        assert_eq!(game1.get_index(2, 1), 13);
        assert_eq!(game1.get_index(3, 4), 22);
        let game2 = Game::start(4, 3, true, false);
        assert_eq!(game2.get_index(1, 1), 7);
        assert_eq!(game2.get_index(1, 2), 8);
        assert_eq!(game2.get_index(2, 1), 13);
        assert_eq!(game2.get_index(3, 4), 22);
    }
}
