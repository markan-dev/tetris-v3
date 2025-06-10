#![feature(generic_arg_infer)]

mod config;

use std::time::SystemTime;

use config::*;
use rand::rng;
use tetris::prelude::*;

fn main() {
    let keyboard = {
        let controls = ControlsImpl::new(&CONTROLS_CONFIG);
        ConsoleKeyboardImpl::new(Box::new(controls))
    };

    let timer = {
        let time_getter = SystemTime::now;
        TimerImpl::new(Box::new(time_getter), Box::new(&DURATION_COMPUTER))
    };

    let ui = {
        let matrix_display =
            ConsoleMatrixDisplayImpl::<MATRIX_SIZE, MATRIX_SIZE>::new(&COLORS);
        let renderer = SpriteRendererImpl::new(&SPRITE_RENDERER_CONFIG, &FONT);
        UiImpl::<_, _, _, _, _, _, BLOCK_QUEUE_SIZE>::new(
            &UI_MESSAGES,
            Box::new(matrix_display),
            Box::new(renderer),
        )
    };

    let components = {
        let board = BoardImpl::<BOARD_WIDTH, BOARD_HEIGHT>::new();
        let bag = BlocksBagImpl::new(&BLOCK_IDS, Box::new(rng()));
        let level_computer = FixedLevelComputerImpl::new(10);
        let score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
        GameComponents {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            ui: Box::new(ui),
        }
    };

    let game = {
        let options = GameOptions {
            initial_level: 1,
            ghost_enabled: true,
        };
        GameImpl::new(&GAME_CONFIG, &options, components)
    };

    let mut controller = GameControllerImpl::new(
        Box::new(timer),
        Box::new(keyboard),
        Box::new(game),
    );

    controller.play();
}
