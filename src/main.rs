pub mod character;
pub mod characters;
pub mod damage;
pub mod macros;
pub mod utils;
use crate::{
    character::{Character, CharacterStats},
    characters::baud::CharacterBaud,
    damage::{MoveResult, Status},
};

extern crate pancurses;

use pancurses::{Input, endwin, initscr, noecho};

struct GameWindow {
    window: pancurses::Window,
    p1_win: pancurses::Window,
    p2_win: pancurses::Window,
    log_border_win: pancurses::Window,
    log_text_win: pancurses::Window,
    input_border_win: pancurses::Window,
    input_text_win: pancurses::Window
}

impl GameWindow {
    fn new() -> Self {
        let window = initscr();
        window.keypad(true);
        window.nodelay(true);
        let (win_y, win_x) = window.get_max_yx();
        let p1_win = window.subwin(6, win_x / 2, 0, 0).unwrap();
        let p2_win = window.subwin(6, win_x / 2, 0, win_x / 2).unwrap();
        let log_border_win = window.subwin(win_y - 9, win_x, 6, 0).unwrap();
        let log_text_win = window.subwin(win_y - 11, win_x-2, 7, 1).unwrap();
        let input_border_win = window.subwin(3, win_x, win_y - 3, 0).unwrap();
        let input_text_win = window.subwin(1, win_x-1, win_y - 2, 1).unwrap();
        input_text_win.printw("> ");
        window.mv(input_text_win.get_beg_y(), 3);
        log_text_win.scrollok(true);

        noecho();

        GameWindow {
            window,
            p1_win,
            p2_win,
            log_border_win,
            log_text_win,
            input_border_win,
            input_text_win,
        }
    }

    fn refresh_all(&self) {
        self.window.refresh();
        self.p1_win.refresh();
        self.p2_win.refresh();
        self.log_border_win.refresh();
        self.log_text_win.refresh();
        self.input_border_win.refresh();
        self.input_text_win.refresh();
    }

    fn log(&mut self, message: &str) {
        self.log_text_win.printw(format!("{}\n", message));
        self.log_text_win.refresh();
    }

    fn input(&mut self) -> Option<String> {
        let mut input = String::new();
        loop {
            match self.window.getch() {
                Some(Input::Character('\n')) => {self.window.mv(self.input_text_win.get_beg_y(), 3);
                    self.input_text_win.mvprintw(0, 0, "> ");
                    break},
                Some(Input::Character(c)) => {
                    input.push(c);
                    self.input_text_win.clear();

                    self.input_text_win.printw(format!("> {}", &input));
                    self.window.mv(self.input_text_win.get_beg_y(), (&input.len()+3).try_into().unwrap());
                    self.input_text_win.refresh();
                }
                Some(_) => {}
                None => {}
            }
        }
        self.input_text_win.clear();
        self.input_text_win.printw("> ");
        Some(input)
    }

    fn draw_borders(&mut self) {
        self.p1_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.p2_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.log_border_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.input_border_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.refresh_all();
    }
}

fn main() {
    env_logger::init();
    let mut game_window = GameWindow::new();
    loop {
        game_window.draw_borders();
        game_window.log("Welcome to LithiBattleRS!");
        game_window.log("Press Enter to start...");
        if let Some(input) = game_window.input() {
            if input.trim().is_empty() {
                break;
            }
        }
    }
    game_window.window.printw("Hello, world!");
    game_window.window.refresh();
    game_window.window.getch();
    endwin();

    let mut baud: CharacterBaud = CharacterBaud::default();

    let mut duab: CharacterBaud = CharacterBaud::default();
    duab.set_name("Duab".to_string());

    println!("{}", duab.base_stats.health);
    let move_ = baud.moves[0].clone();
    let res = move_.use_move(&mut baud, &mut duab);
    match res {
        MoveResult::Status(status) => {
            duab.apply_effect(status);
        }
        MoveResult::Success => {}
        MoveResult::Statuses(items) => {
            for item in items {
                duab.apply_effect(item);
            }
        }
        MoveResult::Miss => {}
    }
    duab.consume_all();
    println!("{}", duab.base_stats.health);
}
