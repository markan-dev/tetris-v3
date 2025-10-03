use core::time::Duration;

use tetris_core::app::game::state::GameState;

mod block_gen;
mod board;

pub use block_gen::*;
pub use board::*;
use tetris_core::features::bitmap::DisplayBuf;

use crate::ui::config::UiConfig;

pub enum Widget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    Stateless(
        &'a dyn Fn(
            &UiConfig<BLOCK_C>,
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_QUEUE_L,
                BLOCK_CUBE_C,
                MAX_POINTS_C,
            >,
            &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
        ),
    ),
    Stateful(
        &'a mut dyn FnMut(
            &UiConfig<BLOCK_C>,
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_QUEUE_L,
                BLOCK_CUBE_C,
                MAX_POINTS_C,
            >,
            Duration,
            &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
        ),
    ),
}
