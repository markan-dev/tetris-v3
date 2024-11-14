use std::time::{Duration, Instant};

use crossterm::{
    event::{poll, read, Event},
    terminal::enable_raw_mode,
};
use rand::{thread_rng, RngCore};
use tetris::{ConsoleUiImpl, Game, GameController, GameImpl, Ui, CONFIG};

#[allow(unused)]
mod tetris;

fn main() {
    enable_raw_mode().unwrap();

    let input_getter = Box::new(|| {
        if poll(Duration::from_millis(8)).unwrap() {
            if let Event::Key(key) = read().unwrap() {
                return Some(key.code);
            }
        }
        return None;
    });

    let initial_time = Instant::now();
    let time_getter = Box::new(move || initial_time.elapsed());

    let rng: Box<dyn RngCore> = Box::new(thread_rng());
    let ui: Box<dyn Ui> = Box::new(ConsoleUiImpl::new());
    let game: Box<dyn Game> =
        Box::new(GameImpl::<4, 7, 3, 10, 22>::new(&CONFIG.game, rng, ui));

    let mut game_controller = GameController::new(
        &CONFIG.controller,
        input_getter,
        time_getter,
        game,
    );

    game_controller.play();
}
