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
use crate::matrix_ui::bitmap::Bitmap;
pub use value::*;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool;

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>);
}
