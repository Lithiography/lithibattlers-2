pub mod character;
pub mod characters;
pub mod damage;
pub mod logger;
pub mod macros;
pub mod utils;

use crate::{
    character::{Character, CharacterStats},
    characters::{baud::CharacterBaud, lithi::CharacterLithi},
    damage::{MoveResult, Status},
    logger::LOGGER,
};

extern crate pancurses;

use log::info;
use pancurses::{
    COLOR_BLACK, COLOR_PAIR, COLOR_RED, COLOR_WHITE, Input, endwin, init_color, init_pair, initscr,
    noecho, start_color,
};

struct TextWindow {
    background_win: pancurses::Window,
    text_win: pancurses::Window,
}

impl TextWindow {
    fn new(
        main_window: &pancurses::Window,
        nlines: i32,
        ncols: i32,
        begy: i32,
        begx: i32,
    ) -> anyhow::Result<Self> {
        let bgwin = main_window.subwin(nlines, ncols, begy, begx).unwrap();
        Ok(Self {
            background_win: bgwin,
            text_win: main_window
                .subwin(nlines - 2, ncols - 2, begy + 1, begx + 1)
                .unwrap(),
        })
    }

    fn refresh(&self) {
        self.background_win.refresh();
        self.text_win.refresh();
    }
}

struct GameWindow {
    window: pancurses::Window,
    p1_win: TextWindow,
    p2_win: TextWindow,
    log_win: TextWindow,
    input_win: TextWindow,
    running: bool,
}

impl GameWindow {
    fn new() -> Self {
        let window = initscr();
        window.keypad(true);
        window.nodelay(true);
        let (win_y, win_x) = window.get_max_yx();
        let p1_win = TextWindow::new(&window, 6, win_x / 2, 0, 0).unwrap(); //window.subwin(6, win_x / 2, 0, 0).unwrap();
        let p2_win = TextWindow::new(&window, 6, win_x / 2, 0, win_x / 2).unwrap(); //window.subwin(6, win_x / 2, 0, win_x / 2).unwrap();
        let log_win = TextWindow::new(&window, win_y - 9, win_x, 6, 0).unwrap();
        let input_win = TextWindow::new(&window, 3, win_x, win_y - 3, 0).unwrap();
        input_win.text_win.printw("> ");
        window.mv(input_win.text_win.get_beg_y(), 3);
        log_win.text_win.scrollok(true);

        noecho();
        start_color();
        init_pair(1, COLOR_WHITE, COLOR_BLACK);
        init_pair(2, COLOR_RED, COLOR_BLACK);
        init_color(8, 300, 300, 300);
        init_pair(3, 8, COLOR_BLACK);

        GameWindow {
            window,
            p1_win,
            p2_win,
            log_win,
            input_win,
            running: true,
        }
    }

    fn refresh_all(&self) {
        self.window.refresh();
        self.p1_win.refresh();
        self.p2_win.refresh();
        self.log_win.refresh();
        self.input_win.refresh();
    }

    fn log(&mut self, message: &str) {
        self.log_win.text_win.printw(format!("{}\n", message));
        self.log_win.refresh();
    }

    fn process_autofill(&self, input: &str, autofill: &Vec<String>) -> String {
        let mut out_word = "".to_string();
        let mut curr_letters = "".to_string();
        for character in input.chars() {
            curr_letters.push(character);
            for autofill_entry in autofill {
                if autofill_entry.starts_with(&curr_letters) {
                    out_word = String::new();
                    let tmp_word = autofill_entry.to_string();
                    let mut tmp_collection = "".to_string();
                    for char in tmp_word.chars() {
                        tmp_collection.push(char);
                        if !input.starts_with(&tmp_collection) {
                            out_word.push(char);
                        }
                    }
                }
            }
        }
        out_word
    }
    fn draw_input(&mut self, input: &str, autofill: &str) {
        self.redraw();
        self.input_win.text_win.clear();
        self.input_win.text_win.printw(format!("> {}", &input));
        self.input_win.text_win.attron(COLOR_PAIR(3));
        self.input_win.text_win.printw(autofill);
        self.input_win.text_win.attroff(COLOR_PAIR(3));

        self.window.mv(
            self.input_win.text_win.get_beg_y(),
            (&input.len() + 3).try_into().unwrap(),
        );
        self.input_win.text_win.refresh();
    }

    fn input(&mut self, autofill: Vec<String>) -> Option<String> {
        let mut input = String::new();
        loop {
            match self.window.getch() {
                Some(Input::Character('\n')) => {
                    self.window.mv(self.input_win.text_win.get_beg_y(), 3);
                    // self.input_win.text_win.mvprintw(0, 0, "> ");
                    break;
                }
                Some(Input::KeyBackspace) => {
                    input = input[0..input.len() - 2].to_string();
                    let tmp_autofill = self.process_autofill(&input, &autofill);
                    self.draw_input(&input, &tmp_autofill);
                }
                Some(Input::Character(c)) => {
                    input.push(c);
                    self.input_win.text_win.clear();
                    self.input_win.text_win.printw(format!("> {}", &input));
                    self.input_win.text_win.attron(COLOR_PAIR(3));
                    self.input_win
                        .text_win
                        .printw(self.process_autofill(&input, &autofill));
                    self.input_win.text_win.attroff(COLOR_PAIR(3));

                    self.window.mv(
                        self.input_win.text_win.get_beg_y(),
                        (&input.len() + 3).try_into().unwrap(),
                    );
                    self.input_win.text_win.refresh();
                }
                Some(Input::KeyResize) => {}
                Some(_) => {}
                None => {}
            }
        }
        Some(input)
    }

    fn draw_borders(&mut self) {
        self.p1_win.background_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.p2_win.background_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.log_win.background_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.input_win.background_win.border(0, 0, 0, 0, 0, 0, 0, 0);
        self.refresh_all();
    }

    fn redraw(&mut self) {
        // self.window = initscr();
        // self.window.keypad(true);
        // self.window.nodelay(true);
        let (win_y, win_x) = self.window.get_max_yx();
        let p1_win = TextWindow::new(&self.window, 6, win_x / 2, 0, 0).unwrap(); //window.subwin(6, win_x / 2, 0, 0).unwrap();
        let p2_win = TextWindow::new(&self.window, 6, win_x / 2, 0, win_x / 2).unwrap(); //window.subwin(6, win_x / 2, 0, win_x / 2).unwrap();
        let log_win = TextWindow::new(&self.window, win_y - 9, win_x, 6, 0).unwrap();
        let input_win = TextWindow::new(&self.window, 3, win_x, win_y - 3, 0).unwrap();
        input_win.text_win.printw("> ");
        self.window.mv(input_win.text_win.get_beg_y(), 3);
        log_win.text_win.scrollok(true);
        self.log_win.text_win.scrollok(true);
        self.draw_borders();
    }

    fn tick(&mut self) {
        self.draw_borders();
        if let Some(input) = self.input(vec![
            "Skip Turn".to_string(),
            "Punch".to_string(),
            "Laser Gun".to_string(),
        ]) {
            if input.trim() == "q" {
                self.running = false;
                return;
            }
            info!("You entered: {}", input);
        }
    }
    fn main_loop(&mut self) {
        while self.running {
            self.tick();
        }
    }
}

// fn main() {
//     env_logger::init();
//     let mut game_window = GameWindow::new();
//     loop {
//         game_window.draw_borders();
//         game_window.log("Welcome to LithiBattleRS!");
//         game_window.log("Press Enter to start...");
//         if let Some(input) = game_window.input(vec![
//             "Skip Turn".to_string(),
//             "Punch".to_string(),
//             "Laser Gun".to_string(),
//         ]) {
//             if input.trim().is_empty() {
//                 break;
//             }
//             info!("You entered: {}", input);
//         }
//     }
// }
fn init_logger() {
    use log::LevelFilter;
    log::set_logger(&LOGGER)
        .map(|()| log::set_max_level(LevelFilter::Info))
        .expect("Failed to set global logger");
}

struct Game {
    player1: Box<dyn Character>,
    player2: Box<dyn Character>,
    window: GameWindow,
    running: bool,
}

impl Game {
    fn new(player1: Box<dyn Character>, player2: Box<dyn Character>, window: GameWindow) -> Self {
        Game {
            player1,
            player2,
            window,
            running: true,
        }
    }
    fn flush_logger(&mut self) {
        let buf = LOGGER.get_log();
        if !buf.is_empty() {
            for line in buf.lines() {
                self.window.log(line);
            }
        }
    }

    fn tick(&mut self) {
        self.flush_logger();
        self.window.draw_borders();
        if let Some(input) = self.window.input(vec![
            "Skip Turn".to_string(),
            "Punch".to_string(),
            "Laser Gun".to_string(),
        ]) {
            if input.trim() == "q" {
                self.running = false;
                return;
            }
            info!("You entered: {}", input);
        }
    }
    fn main_loop(&mut self) {
        while self.running {
            self.tick();
        }
    }
}
fn main() {
    init_logger();
    let game_window = GameWindow::new();
    let baud: CharacterBaud = CharacterBaud::default();

    let mut duab: CharacterBaud = CharacterBaud::default();
    duab.set_name("Duab".to_string());
    info!("Welcome to LithiBattleRS!");
    info!("Enter q to quit.");
    info!("Enter 'Skip Turn' to skip your turn.");
    info!("Choose your character.");
    info!("Characters:");
    let characters: Vec<Box<dyn Character>> = vec![
        Box::new(CharacterLithi::default()),
        Box::new(CharacterBaud::default()),
    ];
    let mut game = Game::new(Box::new(baud), Box::new(duab), game_window);
    game.main_loop();
    game.window.window.printw("Hello, world!");
    game.window.window.refresh();
    game.window.window.getch();
    endwin();

    println!("{}", game.player2.get_base_stats().health);
    let move_ = game.player1.get_moves()[0].clone();
    let res = move_.use_move(game.player1.as_mut(), game.player2.as_mut());
    match res {
        MoveResult::Status(status) => {
            game.player2.apply_effect(status);
        }
        MoveResult::Success => {}
        MoveResult::Statuses(items) => {
            for item in items {
                game.player2.apply_effect(item);
            }
        }
        MoveResult::Miss => {}
    }
    game.player2.consume_all();
    println!("{}", game.player2.get_base_stats().health);
}
