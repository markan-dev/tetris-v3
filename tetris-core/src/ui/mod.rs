mod block_colors;
mod color;
mod color_palette;
mod transparent;

pub use block_colors::*;
pub use color::*;
pub use color_palette::*;
pub use transparent::*;

pub mod bitmap;
pub mod block_bitmaps;
pub mod font;

use core::time::Duration;

pub trait Ui<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    type GameState;
    fn render(&mut self, state: &Self::GameState, delta: Duration) -> bool;
}
