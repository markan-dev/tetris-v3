mod background;
mod block;
mod block_queue;
mod board;
mod ghost;
mod status;

pub use background::*;
pub use block::*;
pub use block_queue::*;
pub use board::*;
pub use ghost::*;
pub use status::*;
use tetris_core::ui::bitmap::Bitmap;

pub trait StatelessWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    );
}
