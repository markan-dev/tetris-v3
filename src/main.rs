use std::time::SystemTime;

use crossterm::event::KeyCode;
use rand::{thread_rng, RngCore};
use tetris::{
    ConsoleInputReaderImpl, ConsoleUiImpl, Game, GameController, GameImpl,
    InputReader, Timer, TimerImpl, Ui, CONFIG,
};

#[allow(unused)]
mod tetris;

fn main() {
    let input_reader: Box<dyn InputReader<KeyCode>> =
        Box::new(ConsoleInputReaderImpl::new());

    let timer: Box<dyn Timer> =
        Box::new(TimerImpl::new(&CONFIG.timer, SystemTime::now));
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
        GameController::new(&CONFIG.controller, input_reader, game);

    game_controller.play();
}
