mod combo_counter;
mod lines_animation;
mod points_modal;
mod progress_bar;
mod status_modal;
mod value;

use core::time::Duration;

pub use combo_counter::*;
pub use lines_animation::*;
pub use points_modal::*;
pub use progress_bar::*;
pub use status_modal::*;
use tetris_core::ui::bitmap::Bitmap;
pub use value::*;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool;
}
