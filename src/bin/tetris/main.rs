#![feature(generic_arg_infer)]

mod config;

use std::time::SystemTime;

use config::*;
use rand::rng;
use tetris::prelude::*;

fn main() {
    let ui_components = {
        let display =
            ConsoleMatrixDisplayImpl::<MATRIX_SIZE, MATRIX_SIZE>::new(&COLORS);
        let renderer = SpriteRendererImpl::new(&SPRITE_RENDERER_CONFIG, &FONT);

        UiComponents {
            display: Box::new(display),
            renderer: Box::new(renderer),
        }
    };

    let ui = UiImpl::<_, _, _, _, _, _, BLOCK_QUEUE_SIZE>::new(
        &UI_OPTIONS,
        ui_components,
        SPRITE_RENDERER_CONFIG.colors.bg,
    );

    let game_components = {
        let board = BoardImpl::<BOARD_WIDTH, BOARD_HEIGHT>::new();
        let bag = BlocksBagImpl::new(&BLOCK_IDS, Box::new(rng()));
        let level_computer = FixedLevelComputerImpl::new(10);
        let score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);

        GameComponents {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            tick_duration_coputer: Box::new(&TICK_DURATION_COMPUTER),
            ui: Box::new(ui),
        }
    };

    let game = GameImpl::new(&GAME_CONFIG, &GAME_OPTIONS, game_components);

    let mut controller = {
        let time = TimeImpl::new(Box::new(SystemTime::now));
        let keyboard = ConsoleKeyboardImpl::new(&CONTROLS);

        GameControllerImpl::new(
            Box::new(time),
            Box::new(keyboard),
            Box::new(game),
        )
    };

    controller.play();
}
