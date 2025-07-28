use core::time::Duration;

use tetris_core::ColorId;
use tetris_core::game::GameState;

pub struct Widget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    pub trigger:
        fn(&GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>) -> bool,
    pub render: fn(
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
        &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        Duration,
    ),
}
