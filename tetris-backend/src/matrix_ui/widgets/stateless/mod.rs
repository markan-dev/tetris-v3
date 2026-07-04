mod background;
mod block_queue;
mod board;
mod ghost;
mod hold_block;
mod status;

pub use background::*;
pub use block_queue::*;
pub use board::*;
pub use ghost::*;
pub use hold_block::*;
pub use status::*;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::ui::bitmap::Bitmap;

pub trait StatelessWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    #[must_use]
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool;

    fn render(
        &self,
        state: &Self::GameState,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    );
}
