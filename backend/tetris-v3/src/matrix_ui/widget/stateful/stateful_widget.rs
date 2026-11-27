use core::time::Duration;

use crate::matrix_ui::bitmap::Bitmap;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool;

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>);
}
