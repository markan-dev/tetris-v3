#![feature(generic_arg_infer)]

mod config;

use config::*;
use tetris::prelude::*;

fn main() {
    let mut time = TimeImpl::new(std::time::SystemTime::now);
    let mut keyboard = ConsoleKeyboardImpl::new(&CONTROLS);
    let mut board = BoardImpl::new();
    let mut rng = rand::rng();
    let mut bag = BlocksBagImpl::new(&BLOCK_IDS, &mut rng);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let mut display = ConsoleMatrixDisplayImpl::new(&COLORS);
    let mut renderer = SpriteRendererImpl::new(&SPRITE_RENDERER_CONFIG, &FONT);
    let mut ui = UiImpl::new(
        &UI_OPTIONS,
        &mut display,
        &mut renderer,
        SPRITE_RENDERER_CONFIG.colors.bg,
    );
    let components = GameComponents {
        board: &mut board,
        blocks_bag: &mut bag,
        level_computer: &LEVEL_COMPUTER,
        score_computer: &mut score_computer,
        tick_duration_coputer: &TICK_DURATION_COMPUTER,
        ui: &mut ui,
    };
    let mut game = GameImpl::new(&GAME_CONFIG, &GAME_OPTIONS, components);
    let mut controller =
        GameControllerImpl::new(&mut time, &mut keyboard, &mut game);

    controller.play();
}
