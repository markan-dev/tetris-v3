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
use tetris_core::game::GameEvent;
use tetris_core::ui::DisplayBuf;

pub trait StatelessWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool;

    fn render(
        &self,
        state: &Self::GameState,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    );
}
