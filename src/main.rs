use std::time::Duration;

use crossterm::{
    event::{poll, read, Event},
    terminal::enable_raw_mode,
};
use rand::{thread_rng, RngCore};
use tetris::{
    ConsoleUiImpl, Game, GameController, GameImpl, Timer, TimerImpl, Ui, CONFIG,
};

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

    let timer: Box<dyn Timer> = Box::new(TimerImpl::new(&CONFIG.timer));
    let rng: Box<dyn RngCore> = Box::new(thread_rng());
    let ui: Box<dyn Ui> = Box::new(ConsoleUiImpl::new());
    let game: Box<dyn Game> = Box::new(GameImpl::<
        { CONFIG.block.size },
        { CONFIG.block.count },
        { CONFIG.block.queue_size },
        { CONFIG.board.width },
        { CONFIG.board.height },
    >::new(&CONFIG.game, timer, rng, ui));

    let mut game_controller =
        GameController::new(&CONFIG.controller, input_getter, game);

    game_controller.play();
}
