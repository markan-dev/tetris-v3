#![feature(trait_alias)]
#![allow(unused)]
use std::time::{Duration, SystemTime};

use rand::thread_rng;
use tetris::{
    ConsoleInputReaderImpl, ConsoleUiImpl, FixedLevelComputerImpl,
    GameController, GameImpl, GameOptions, TimerImpl, CONFIG,
};

mod tetris;

fn main() {
    let input_reader = ConsoleInputReaderImpl::new();
    let initial_level = 1;
    let time_getter = SystemTime::now;
    let tick_duration_computer = |level| {
        Duration::from_millis(
            ((0.8 - (level - 1) as f64 * 0.007).powi(level as i32 - 1)
                * 1000f64) as u64,
        )
    };
    let level_computer = FixedLevelComputerImpl::new(10);
    let timer = TimerImpl::new(
        initial_level,
        Box::new(time_getter),
        Box::new(tick_duration_computer),
    );
    let rng = thread_rng();
    let ui = ConsoleUiImpl::new();
    let game = GameImpl::<
        { CONFIG.block.size },
        { CONFIG.block.count },
        { CONFIG.block.queue_size },
        { CONFIG.board.width },
        { CONFIG.board.height },
    >::new(
        &CONFIG.game,
        GameOptions { initial_level },
        Box::new(level_computer),
        Box::new(timer),
        Box::new(rng),
        Box::new(ui),
    );

    let mut game_controller = GameController::new(
        &CONFIG.controller,
        Box::new(input_reader),
        Box::new(game),
    );

    game_controller.play();
}
