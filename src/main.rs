#![feature(trait_alias)]
use std::time::SystemTime;

use rand::thread_rng;
use tetris::{
    ConsoleInputReaderImpl, ConsoleUiImpl, GameController, GameImpl, TimerImpl,
    CONFIG,
};

mod tetris;

fn main() {
    let mut game_controller = GameController::new(
        &CONFIG.controller,
        Box::new(ConsoleInputReaderImpl::new()),
        Box::new(GameImpl::<
            { CONFIG.block.size },
            { CONFIG.block.count },
            { CONFIG.block.queue_size },
            { CONFIG.board.width },
            { CONFIG.board.height },
        >::new(
            &CONFIG.game,
            Box::new(TimerImpl::new(&CONFIG.timer, Box::new(SystemTime::now))),
            Box::new(thread_rng()),
            Box::new(ConsoleUiImpl::new()),
        )),
    );

    game_controller.play();
}
