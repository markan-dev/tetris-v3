mod background;
mod block_queue;
mod board;
mod hold_block;
mod status;

pub use background::*;
pub use block_queue::*;
pub use board::*;
pub use hold_block::*;
pub use status::*;
use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::game::GameEvent;
use tetris_core::game::state::GameState;

pub trait StatelessWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
{
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool;

    fn render(
        &self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    );
}
