mod animated_value;
mod lines_animation;

use core::time::Duration;

pub use animated_value::*;
pub use lines_animation::*;
use tetris_core::ui::bitmap::Bitmap;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool;
}
