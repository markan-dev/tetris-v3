mod background;
mod block;
mod board;
mod centered_blocks;

pub use background::*;
pub use block::*;
pub use board::*;
pub use centered_blocks::*;
use crate::matrix_ui::bitmap::Bitmap;

pub trait StatelessWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    );
}
