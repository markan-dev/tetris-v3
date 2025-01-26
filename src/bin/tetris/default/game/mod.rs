pub mod controller;

use rand::thread_rng;
use tetris::config::Config;
use tetris::core::computer::level::r#impl::FixedLevelComputerImpl;
use tetris::core::computer::score::r#impl::ScoreComputerImpl;
use tetris::core::game::Game;
use tetris::core::game::r#impl::GameImpl;
use tetris::input::map::controls::KeyId;
use tetris::ui::Ui;

use super::timer::create_default_timer;

pub fn create_default_game<
    T: KeyId,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>(
    config: &'static Config<T, BLOCK_SIZE, BLOCK_COUNT>,
    ui: impl Ui<{ BOARD_WIDTH }, { BOARD_HEIGHT }, { BLOCK_QUEUE_SIZE }> + 'static,
) -> impl Game {
    let timer = create_default_timer(config.game_options.initial_level);
    let level_computer = FixedLevelComputerImpl::new(10);
    let score_computer = ScoreComputerImpl::new(&config.score_computer);
    let rng = thread_rng();

    GameImpl::<
        { BLOCK_SIZE },
        { BLOCK_COUNT },
        { BLOCK_QUEUE_SIZE },
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
    >::new(
        &config.game,
        &config.game_options,
        Box::new(level_computer),
        Box::new(score_computer),
        Box::new(timer),
        Box::new(rng),
        Box::new(ui),
    )
}
